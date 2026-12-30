use crate::db::Db;
use rusqlite::{Connection, ErrorCode, OptionalExtension, Row, params};
use serde::Serialize;
use tauri::State;

const MAX_NAME_CHARS: usize = 80;
/// Rs. 1 crore, in paisa. Guards against typing mistakes and overflow.
const MAX_PRICE: i64 = 1_000_000_000;
const DUPLICATE: &str = "A product with this name already exists.";
const MISSING: &str = "This product no longer exists.";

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
        return DUPLICATE.into();
    }
    eprintln!("database error: {error}");
    "The database could not complete the request.".into()
}

fn list(conn: &Connection) -> Result<Vec<Product>, String> {
    let mut statement = conn
        .prepare(
            "SELECT id, name, price, owner_name FROM products
             WHERE deleted_at IS NULL ORDER BY name COLLATE NOCASE",
        )
        .map_err(database_error)?;
    let rows = statement.query_map([], from_row).map_err(database_error)?;
    rows.collect::<rusqlite::Result<_>>().map_err(database_error)
}

/// Re-adding the name of a deleted product brings that product back.
fn create(conn: &Connection, name: &str, price: i64, owner: &str) -> Result<(), String> {
    let name = clean_name(name, "Product name")?;
    let owner = clean_name(owner, "Owner name")?;
    check_price(price)?;
    let changed = conn
        .execute(
            "INSERT INTO products (name, price, owner_name) VALUES (?1, ?2, ?3)
             ON CONFLICT (name) DO UPDATE SET
                 name = excluded.name, price = excluded.price,
                 owner_name = excluded.owner_name, deleted_at = NULL,
                 updated_at = excluded.updated_at
             WHERE products.deleted_at IS NOT NULL",
            params![name, price, owner],
        )
        .map_err(database_error)?;
    if changed == 0 {
        return Err(DUPLICATE.into());
    }
    Ok(())
}

/// Orders keep their own snapshots, so this only affects future orders.
fn update(
    conn: &Connection,
    id: i64,
    name: &str,
    price: i64,
    owner: &str,
) -> Result<(), String> {
    let name = clean_name(name, "Product name")?;
    let owner = clean_name(owner, "Owner name")?;
    check_price(price)?;
    let changed = conn
        .execute(
            "UPDATE products SET name = ?1, price = ?2, owner_name = ?3,
                 updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             WHERE id = ?4 AND deleted_at IS NULL",
            params![name, price, owner, id],
        )
        .map_err(database_error)?;
    if changed == 0 {
        return Err(MISSING.into());
    }
    Ok(())
}

/// Removes an unused product. One with orders is only hidden, to keep history.
fn delete(conn: &mut Connection, id: i64) -> Result<(), String> {
    let tx = conn.transaction().map_err(database_error)?;
    let has_orders: bool = tx
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM orders WHERE product_id = products.id)
             FROM products WHERE id = ?1 AND deleted_at IS NULL",
            [id],
            |row| row.get(0),
        )
        .optional()
        .map_err(database_error)?
        .ok_or(MISSING)?;
    let sql = if has_orders {
        "UPDATE products SET deleted_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?1"
    } else {
        "DELETE FROM products WHERE id = ?1"
    };
    tx.execute(sql, [id]).map_err(database_error)?;
    tx.commit().map_err(database_error)
}

fn with_connection<T>(
    db: &Db,
    action: impl FnOnce(&mut Connection) -> Result<T, String>,
) -> Result<T, String> {
    let mut conn = db.0.lock().map_err(|_| "The database is unavailable.".to_string())?;
    action(&mut conn)
}

#[tauri::command]
pub fn list_products(db: State<Db>) -> Result<Vec<Product>, String> {
    with_connection(&db, |conn| list(conn))
}

#[tauri::command]
pub fn create_product(
    db: State<Db>,
    name: String,
    price: i64,
    owner_name: String,
) -> Result<(), String> {
    with_connection(&db, |conn| create(conn, &name, price, &owner_name))
}

#[tauri::command]
pub fn update_product(
    db: State<Db>,
    id: i64,
    name: String,
    price: i64,
    owner_name: String,
) -> Result<(), String> {
    with_connection(&db, |conn| update(conn, id, &name, price, &owner_name))
}

#[tauri::command]
pub fn delete_product(db: State<Db>, id: i64) -> Result<(), String> {
    with_connection(&db, |conn| delete(conn, id))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn database() -> Connection {
        let mut conn = Connection::open_in_memory().unwrap();
        crate::db::prepare(&mut conn).unwrap();
        conn
    }

    fn add_order(conn: &Connection, product_id: i64) {
        conn.execute(
            "INSERT INTO orders (order_number, product_id, product_name_snapshot,
                 product_price_snapshot, owner_name_snapshot, count, total_sale)
             VALUES (1, ?1, 'Zarda', 15000, 'Ali', 1, 15000)",
            [product_id],
        )
        .unwrap();
    }

    fn count(conn: &Connection, table: &str) -> i64 {
        conn.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
            .unwrap()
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
        assert_eq!(create(&conn, "zarda ", 100, "Sana").unwrap_err(), DUPLICATE);
    }

    #[test]
    fn editing_leaves_old_orders_unchanged() {
        let conn = database();
        create(&conn, "Zarda", 15000, "Ali").unwrap();
        add_order(&conn, 1);
        update(&conn, 1, "Sweet Rice", 18000, "Sana").unwrap();
        let old: (String, i64, String) = conn
            .query_row(
                "SELECT product_name_snapshot, product_price_snapshot,
                     owner_name_snapshot FROM orders",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap();
        assert_eq!(old, ("Zarda".into(), 15000, "Ali".into()));
        assert_eq!(list(&conn).unwrap()[0].price, 18000);
        assert!(update(&conn, 999, "X", 100, "Ali").is_err());
    }

    #[test]
    fn deleting_an_unused_product_removes_it() {
        let mut conn = database();
        create(&conn, "Zarda", 15000, "Ali").unwrap();
        delete(&mut conn, 1).unwrap();
        assert_eq!(count(&conn, "products"), 0);
        assert!(delete(&mut conn, 1).is_err());
    }

    #[test]
    fn deleting_a_sold_product_keeps_history_and_can_be_restored() {
        let mut conn = database();
        create(&conn, "Zarda", 15000, "Ali").unwrap();
        add_order(&conn, 1);
        delete(&mut conn, 1).unwrap();
        assert!(list(&conn).unwrap().is_empty());
        assert_eq!(count(&conn, "orders"), 1);
        create(&conn, "zarda", 20000, "Sana").unwrap();
        assert_eq!(list(&conn).unwrap()[0].price, 20000);
        assert_eq!(count(&conn, "products"), 1);
    }
}
