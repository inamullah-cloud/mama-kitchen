use crate::{db::Db, orders::database_error};
use rusqlite::{Connection, params};
use serde::Serialize;
use tauri::State;

/// Rs. 10 billion, in paisa. Guards against typing mistakes and overflow.
const MAX_EXPENSE: i64 = 1_000_000_000_000;

/// What the customer's receipt shows. Expense and profit are left out on purpose.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Receipt {
    order_number: i64,
    product_name: String,
    /// Money is in paisa.
    unit_price: i64,
    count: i64,
    total_sale: i64,
    customer_name: Option<String>,
    phone: Option<String>,
    address: Option<String>,
    /// UTC, ISO 8601.
    delivered_at: String,
}

/// Marks a pending order delivered and stores its expense and profit for good.
fn deliver(conn: &mut Connection, number: i64, expense: i64) -> Result<Receipt, String> {
    if !(0..=MAX_EXPENSE).contains(&expense) {
        return Err("Expense must be zero or more.".into());
    }
    let tx = conn.transaction().map_err(database_error)?;
    let changed = tx
        .execute(
            "UPDATE orders SET status = 'DELIVERED', expense = ?2,
                 profit = total_sale - ?2,
                 delivered_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             WHERE order_number = ?1 AND status = 'PENDING'",
            params![number, expense],
        )
        .map_err(database_error)?;
    if changed == 0 {
        return Err("This order is not pending any more.".into());
    }
    let receipt = tx
        .query_row(
            "SELECT order_number, product_name_snapshot, product_price_snapshot, count,
                 total_sale, customer_name, phone, address, delivered_at
             FROM orders WHERE order_number = ?1",
            [number],
            |row| {
                Ok(Receipt {
                    order_number: row.get(0)?,
                    product_name: row.get(1)?,
                    unit_price: row.get(2)?,
                    count: row.get(3)?,
                    total_sale: row.get(4)?,
                    customer_name: row.get(5)?,
                    phone: row.get(6)?,
                    address: row.get(7)?,
                    delivered_at: row.get(8)?,
                })
            },
        )
        .map_err(database_error)?;
    tx.commit().map_err(database_error)?;
    Ok(receipt)
}

#[tauri::command]
pub fn deliver_order(
    db: State<Db>,
    order_number: i64,
    expense: i64,
) -> Result<Receipt, String> {
    db.run(|conn| deliver(conn, order_number, expense))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Three pending orders of Rs. 300 each.
    fn database() -> Connection {
        let mut conn = Connection::open_in_memory().unwrap();
        crate::db::prepare(&mut conn).unwrap();
        conn.execute_batch(
            "INSERT INTO products (name, price, owner_name) VALUES ('Zarda', 15000, 'Ali');
             INSERT INTO orders (order_number, product_id, product_name_snapshot,
                 product_price_snapshot, owner_name_snapshot, count, total_sale)
             VALUES (1, 1, 'Zarda', 15000, 'Ali', 2, 30000),
                    (2, 1, 'Zarda', 15000, 'Ali', 2, 30000),
                    (3, 1, 'Zarda', 15000, 'Ali', 2, 30000);",
        )
        .unwrap();
        conn
    }

    fn saved(conn: &Connection, number: i64) -> (String, Option<i64>, Option<i64>) {
        conn.query_row(
            "SELECT status, expense, profit FROM orders WHERE order_number = ?1",
            [number],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap()
    }

    #[test]
    fn saves_profit_for_different_expenses() {
        let mut conn = database();
        for (number, expense, profit) in [(1, 0, 30000), (2, 12550, 17450), (3, 40000, -10000)] {
            let receipt = deliver(&mut conn, number, expense).unwrap();
            assert_eq!(receipt.total_sale, 30000);
            assert_eq!(
                saved(&conn, number),
                ("DELIVERED".into(), Some(expense), Some(profit))
            );
        }
    }

    #[test]
    fn an_order_is_delivered_only_once() {
        let mut conn = database();
        deliver(&mut conn, 1, 100).unwrap();
        assert!(deliver(&mut conn, 1, 200).is_err());
        assert_eq!(saved(&conn, 1).1, Some(100));
    }

    #[test]
    fn a_bad_request_changes_nothing() {
        let mut conn = database();
        assert!(deliver(&mut conn, 1, -1).is_err());
        assert!(deliver(&mut conn, 99, 0).is_err());
        assert_eq!(saved(&conn, 1), ("PENDING".into(), None, None));
    }
}
