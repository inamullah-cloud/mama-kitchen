use crate::{db::Db, orders::database_error};
use rusqlite::{Connection, params};
use serde::Serialize;
use tauri::State;

#[derive(Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Totals {
    orders: i64,
    items: i64,
    /// Money is in paisa.
    sales: i64,
    expense: i64,
    profit: i64,
}

#[derive(Debug, Serialize)]
pub struct OwnerTotals {
    owner: String,
    #[serde(flatten)]
    totals: Totals,
}

#[derive(Debug, Serialize)]
pub struct Summary {
    /// The local calendar day, YYYY-MM-DD.
    date: String,
    owners: Vec<OwnerTotals>,
    grand: Totals,
}

/// Delivered orders of one local day, grouped by owner. `None` means today.
fn summarise(conn: &Connection, day: Option<&str>) -> Result<Summary, String> {
    let date: String = conn
        .query_row(
            "SELECT COALESCE(?1, date('now', 'localtime'))",
            params![day],
            |row| row.get(0),
        )
        .map_err(database_error)?;
    let mut statement = conn
        .prepare(
            "SELECT owner_name_snapshot, count(*), sum(count), sum(total_sale),
                 sum(expense), sum(profit)
             FROM orders
             WHERE status = 'DELIVERED' AND date(delivered_at, 'localtime') = ?1
             GROUP BY owner_name_snapshot COLLATE NOCASE
             ORDER BY owner_name_snapshot COLLATE NOCASE",
        )
        .map_err(database_error)?;
    let owners = statement
        .query_map([&date], |row| {
            Ok(OwnerTotals {
                owner: row.get(0)?,
                totals: Totals {
                    orders: row.get(1)?,
                    items: row.get(2)?,
                    sales: row.get(3)?,
                    expense: row.get(4)?,
                    profit: row.get(5)?,
                },
            })
        })
        .map_err(database_error)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(database_error)?;

    let mut grand = Totals::default();
    for OwnerTotals { totals, .. } in &owners {
        grand.orders += totals.orders;
        grand.items += totals.items;
        grand.sales += totals.sales;
        grand.expense += totals.expense;
        grand.profit += totals.profit;
    }
    Ok(Summary { date, owners, grand })
}

#[tauri::command]
pub fn daily_summary(db: State<Db>) -> Result<Summary, String> {
    db.run(|conn| summarise(conn, None))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn add(conn: &Connection, number: i64, owner: &str, count: i64, expense: i64, when: &str) {
        conn.execute(
            "INSERT INTO orders (order_number, product_id, product_name_snapshot,
                 product_price_snapshot, owner_name_snapshot, count, total_sale,
                 status, expense, profit, delivered_at)
             VALUES (?1, 1, 'Zarda', 100, ?2, ?3, 100 * ?3,
                 'DELIVERED', ?4, 100 * ?3 - ?4, ?5)",
            params![number, owner, count, expense, when],
        )
        .unwrap();
    }

    fn database() -> Connection {
        let mut conn = Connection::open_in_memory().unwrap();
        crate::db::prepare(&mut conn).unwrap();
        conn.execute_batch(
            "INSERT INTO products (name, price, owner_name) VALUES ('Zarda', 100, 'Ali');
             INSERT INTO orders (order_number, product_id, product_name_snapshot,
                 product_price_snapshot, owner_name_snapshot, count, total_sale)
             VALUES (99, 1, 'Zarda', 100, 'Ali', 5, 500);",
        )
        .unwrap();
        conn
    }

    #[test]
    fn groups_the_day_by_owner_with_grand_totals() {
        let conn = database();
        add(&conn, 1, "Sana", 3, 400, "2026-12-30T12:00:00.000Z");
        add(&conn, 2, "Ali", 2, 50, "2026-12-30T12:00:00.000Z");
        add(&conn, 3, "ali", 1, 25, "2026-12-30T12:30:00.000Z");
        add(&conn, 4, "Ali", 9, 0, "2026-12-29T12:00:00.000Z");
        let summary = summarise(&conn, Some("2026-12-30")).unwrap();

        assert_eq!(summary.owners.len(), 2);
        assert_eq!(
            summary.owners[0].totals,
            Totals { orders: 2, items: 3, sales: 300, expense: 75, profit: 225 }
        );
        assert_eq!(summary.owners[1].totals.profit, -100);
        assert_eq!(
            summary.grand,
            Totals { orders: 3, items: 6, sales: 600, expense: 475, profit: 125 }
        );
    }

    #[test]
    fn a_day_without_deliveries_is_empty() {
        let summary = summarise(&database(), None).unwrap();
        assert!(summary.owners.is_empty());
        assert_eq!(summary.grand, Totals::default());
    }
}
