use crate::db::Db;
use rusqlite::{Connection, ErrorCode, Row, params};
use serde::Serialize;
use tauri::State;

const MAX_NAME_CHARS: usize = 80;
/// Rs. 1 crore, in paisa. Guards against typing mistakes and overflow.
const MAX_PRICE: i64 = 1_000_000_000;
const SELECT: &str = "SELECT id, name, price, owner_name FROM products";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Product {
    id: i64,
    name: String,
    /// In paisa.
    price: i64,
    owner_name: String,
}

fn from_row(row: &Row) -> rusqlite::Result<Product> {
    Ok(Product {
        id: row.get(0)?,
        name: row.get(1)?,
        price: row.get(2)?,
        owner_name: row.get(3)?,
    })
}

/// Trims the text and collapses repeated spaces, then checks its length.
fn clean_name(value: &str, label: &str) -> Result<String, String> {
    let name = value.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() {
        return Err(format!("{label} is required."));
    }
    if name.chars().count() > MAX_NAME_CHARS {
        return Err(format!("{label} must be {MAX_NAME_CHARS} characters or fewer."));
    }
    Ok(name)
}

fn check_price(price: i64) -> Result<(), String> {
    if !(0..=MAX_PRICE).contains(&price) {
        return Err("Price must be between Rs. 0 and Rs. 10,000,000.".into());
    }
    Ok(())
}

fn database_error(error: rusqlite::Error) -> String {
    if error.sqlite_error_code() == Some(ErrorCode::ConstraintViolation) {
        return "A product with this name already exists.".into();
    }
    eprintln!("database error: {error}");
    "The database could not complete the request.".into()
}

fn list(conn: &Connection) -> Result<Vec<Product>, String> {
    let sql = format!("{SELECT} ORDER BY name COLLATE NOCASE");
    let mut statement = conn.prepare(&sql).map_err(database_error)?;
    let rows = statement.query_map([], from_row).map_err(database_error)?;
    rows.collect::<rusqlite::Result<_>>().map_err(database_error)
}

fn create(conn: &Connection, name: &str, price: i64, owner: &str) -> Result<Product, String> {
    let name = clean_name(name, "Product name")?;
    let owner = clean_name(owner, "Owner name")?;
    check_price(price)?;
    conn.query_row(
        "INSERT INTO products (name, price, owner_name) VALUES (?1, ?2, ?3)
         RETURNING id, name, price, owner_name",
        params![name, price, owner],
        from_row,
    )
    .map_err(database_error)
}

/// Orders keep their own price snapshot, so this only affects future orders.
fn set_price(conn: &Connection, id: i64, price: i64) -> Result<(), String> {
    check_price(price)?;
    let changed = conn
        .execute(
            "UPDATE products SET price = ?1,
                 updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             WHERE id = ?2",
            params![price, id],
        )
        .map_err(database_error)?;
    if changed == 0 {
        return Err("This product no longer exists.".into());
    }
    Ok(())
}

fn with_connection<T>(
    db: &Db,
    action: impl FnOnce(&Connection) -> Result<T, String>,
) -> Result<T, String> {
    let conn = db.0.lock().map_err(|_| "The database is unavailable.".to_string())?;
    action(&conn)
}

#[tauri::command]
pub fn list_products(db: State<Db>) -> Result<Vec<Product>, String> {
    with_connection(&db, list)
}

#[tauri::command]
pub fn create_product(
    db: State<Db>,
    name: String,
    price: i64,
    owner_name: String,
) -> Result<Product, String> {
    with_connection(&db, |conn| create(conn, &name, price, &owner_name))
}

#[tauri::command]
pub fn update_product_price(db: State<Db>, id: i64, price: i64) -> Result<(), String> {
    with_connection(&db, |conn| set_price(conn, id, price))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn database() -> Connection {
        let mut conn = Connection::open_in_memory().unwrap();
        crate::db::prepare(&mut conn).unwrap();
        conn
    }

    #[test]
    fn creates_and_lists_products_for_different_owners() {
        let conn = database();
        create(&conn, "  Zarda ", 15000, "Ali").unwrap();
        create(&conn, "Chicken   Biryani", 25000, "Sana").unwrap();
        let names: Vec<_> = list(&conn).unwrap().into_iter().map(|p| p.name).collect();
        assert_eq!(names, ["Chicken Biryani", "Zarda"]);
    }

    #[test]
    fn rejects_bad_input_and_duplicates() {
        let conn = database();
        assert!(create(&conn, " ", 100, "Ali").is_err());
        assert!(create(&conn, "Zarda", 100, "").is_err());
        assert!(create(&conn, "Zarda", -1, "Ali").is_err());
        create(&conn, "Zarda", 100, "Ali").unwrap();
        let error = create(&conn, "zarda ", 100, "Sana").unwrap_err();
        assert_eq!(error, "A product with this name already exists.");
    }

    #[test]
    fn new_price_leaves_old_orders_unchanged() {
        let conn = database();
        let product = create(&conn, "Zarda", 15000, "Ali").unwrap();
        conn.execute(
            "INSERT INTO orders (order_number, product_id, product_name_snapshot,
                 product_price_snapshot, owner_name_snapshot, count, total_sale)
             VALUES (1, ?1, 'Zarda', 15000, 'Ali', 1, 15000)",
            [product.id],
        )
        .unwrap();
        set_price(&conn, product.id, 18000).unwrap();
        let old: i64 = conn
            .query_row("SELECT product_price_snapshot FROM orders", [], |r| r.get(0))
            .unwrap();
        assert_eq!(old, 15000);
        assert_eq!(list(&conn).unwrap()[0].price, 18000);
        assert!(set_price(&conn, 999, 100).is_err());
    }
}
