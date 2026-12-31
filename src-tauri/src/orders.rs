use crate::db::Db;
use rusqlite::{Connection, OptionalExtension, Row, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use tauri::State;

const MAX_COUNT: i64 = 1000;

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewOrder {
    product_id: i64,
    count: i64,
    customer_name: String,
    phone: String,
    address: String,
    notes: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingOrder {
    order_number: i64,
    product_name: String,
    owner_name: String,
    count: i64,
    /// In paisa.
    total_sale: i64,
    customer_name: Option<String>,
    phone: Option<String>,
    address: Option<String>,
    notes: Option<String>,
    /// UTC, ISO 8601.
    created_at: String,
}

fn from_row(row: &Row) -> rusqlite::Result<PendingOrder> {
    Ok(PendingOrder {
        order_number: row.get(0)?,
        product_name: row.get(1)?,
        owner_name: row.get(2)?,
        count: row.get(3)?,
        total_sale: row.get(4)?,
        customer_name: row.get(5)?,
        phone: row.get(6)?,
        address: row.get(7)?,
        notes: row.get(8)?,
        created_at: row.get(9)?,
    })
}

pub(crate) fn database_error(error: rusqlite::Error) -> String {
    eprintln!("database error: {error}");
    "The database could not complete the request.".into()
}

/// Blank text is stored as NULL.
fn optional(value: &str, label: &str, max: usize) -> Result<Option<String>, String> {
    let value = value.trim();
    if value.chars().count() > max {
        return Err(format!("{label} must be {max} characters or fewer."));
    }
    Ok((!value.is_empty()).then(|| value.to_string()))
}

/// Books a pending order and returns its number.
fn book(conn: &mut Connection, order: &NewOrder) -> Result<i64, String> {
    if !(1..=MAX_COUNT).contains(&order.count) {
        return Err(format!("Count must be between 1 and {MAX_COUNT}."));
    }
    let customer = optional(&order.customer_name, "Customer name", 80)?;
    let phone = optional(&order.phone, "Phone", 30)?;
    let address = optional(&order.address, "Address", 200)?;
    let notes = optional(&order.notes, "Notes", 500)?;

    // The write lock is taken first, so two bookings can't get the same number.
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(database_error)?;
    let (name, price, owner): (String, i64, String) = tx
        .query_row(
            "SELECT name, price, owner_name FROM products
             WHERE id = ?1 AND deleted_at IS NULL",
            [order.product_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()
        .map_err(database_error)?
        .ok_or("This product no longer exists.")?;
    let number: i64 = tx
        .query_row(
            "SELECT COALESCE(MAX(order_number), 0) + 1 FROM orders",
            [],
            |row| row.get(0),
        )
        .map_err(database_error)?;
    tx.execute(
        "INSERT INTO orders (order_number, product_id, product_name_snapshot,
             product_price_snapshot, owner_name_snapshot, count, total_sale,
             customer_name, phone, address, notes)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![
            number,
            order.product_id,
            name,
            price,
            owner,
            order.count,
            price * order.count,
            customer,
            phone,
            address,
            notes
        ],
    )
    .map_err(database_error)?;
    tx.commit().map_err(database_error)?;
    Ok(number)
}

fn pending(conn: &Connection, newest_first: bool) -> Result<Vec<PendingOrder>, String> {
    let direction = if newest_first { "DESC" } else { "ASC" };
    let sql = format!(
        "SELECT order_number, product_name_snapshot, owner_name_snapshot, count,
             total_sale, customer_name, phone, address, notes, created_at
         FROM orders WHERE status = 'PENDING' ORDER BY order_number {direction}"
    );
    let mut statement = conn.prepare(&sql).map_err(database_error)?;
    let rows = statement.query_map([], from_row).map_err(database_error)?;
    rows.collect::<rusqlite::Result<_>>().map_err(database_error)
}

#[tauri::command]
pub fn book_order(db: State<Db>, order: NewOrder) -> Result<i64, String> {
    db.run(|conn| book(conn, &order))
}

#[tauri::command]
pub fn list_pending_orders(
    db: State<Db>,
    newest_first: bool,
) -> Result<Vec<PendingOrder>, String> {
    db.run(|conn| pending(conn, newest_first))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn database() -> Connection {
        let mut conn = Connection::open_in_memory().unwrap();
        crate::db::prepare(&mut conn).unwrap();
        conn.execute(
            "INSERT INTO products (name, price, owner_name) VALUES ('Zarda', 15000, 'Ali')",
            [],
        )
        .unwrap();
        conn
    }

    fn order(count: i64) -> NewOrder {
        NewOrder { product_id: 1, count, ..NewOrder::default() }
    }

    #[test]
    fn numbers_orders_in_sequence_and_sorts_them() {
        let mut conn = database();
        for expected in 1..=3 {
            assert_eq!(book(&mut conn, &order(1)).unwrap(), expected);
        }
        let numbers = |newest| {
            let list = pending(&conn, newest).unwrap();
            list.iter().map(|o| o.order_number).collect::<Vec<_>>()
        };
        assert_eq!(numbers(false), [1, 2, 3]);
        assert_eq!(numbers(true), [3, 2, 1]);
    }

    #[test]
    fn keeps_the_price_at_booking_time() {
        let mut conn = database();
        book(&mut conn, &order(2)).unwrap();
        conn.execute("UPDATE products SET price = 20000", []).unwrap();
        book(&mut conn, &order(2)).unwrap();
        let totals: Vec<_> = pending(&conn, false)
            .unwrap()
            .iter()
            .map(|o| o.total_sale)
            .collect();
        assert_eq!(totals, [30000, 40000]);
    }

    #[test]
    fn stores_blank_details_as_empty() {
        let mut conn = database();
        let mut new = order(1);
        new.customer_name = "  Hina ".into();
        new.phone = "   ".into();
        book(&mut conn, &new).unwrap();
        let saved = &pending(&conn, false).unwrap()[0];
        assert_eq!(saved.customer_name.as_deref(), Some("Hina"));
        assert_eq!(saved.phone, None);
    }

    #[test]
    fn rejects_bad_counts_and_deleted_products() {
        let mut conn = database();
        assert!(book(&mut conn, &order(0)).is_err());
        assert!(book(&mut conn, &order(MAX_COUNT + 1)).is_err());
        conn.execute("UPDATE products SET deleted_at = 'x'", []).unwrap();
        assert!(book(&mut conn, &order(1)).is_err());
        assert!(pending(&conn, false).unwrap().is_empty());
    }
}
