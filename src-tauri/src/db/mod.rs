use rusqlite::Connection;
use std::{error::Error, fs, path::Path, sync::Mutex};

const DB_FILE: &str = "mama-kitchen.db";
const SCHEMA_VERSION: i64 = 1;

/// The single database connection, shared by all backend commands.
pub struct Db(pub Mutex<Connection>);

pub fn open(data_dir: &Path) -> Result<Db, Box<dyn Error>> {
    fs::create_dir_all(data_dir)?;
    let mut conn = Connection::open(data_dir.join(DB_FILE))?;
    prepare(&mut conn)?;
    Ok(Db(Mutex::new(conn)))
}

pub(crate) fn prepare(conn: &mut Connection) -> Result<(), Box<dyn Error>> {
    conn.pragma_update(None, "foreign_keys", true)?;
    migrate(conn)
}

/// Creates the tables once. An app update never wipes existing records.
fn migrate(conn: &mut Connection) -> Result<(), Box<dyn Error>> {
    let version: i64 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    if version > SCHEMA_VERSION {
        return Err("database was created by a newer version of Mama Kitchen".into());
    }
    if version == 0 {
        let tx = conn.transaction()?;
        tx.execute_batch(include_str!("schema.sql"))?;
        tx.pragma_update(None, "user_version", SCHEMA_VERSION)?;
        tx.commit()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn database_with_product() -> Connection {
        let mut conn = Connection::open_in_memory().unwrap();
        prepare(&mut conn).unwrap();
        conn.execute(
            "INSERT INTO products (name, price, owner_name) VALUES ('Biryani', 25000, 'Sana')",
            [],
        )
        .unwrap();
        conn
    }

    fn add_order(conn: &Connection, product_id: i64, total: i64) -> rusqlite::Result<usize> {
        conn.execute(
            "INSERT INTO orders (order_number, product_id, product_name_snapshot,
                 product_price_snapshot, owner_name_snapshot, count, total_sale)
             VALUES (1, ?1, 'Biryani', 25000, 'Sana', 2, ?2)",
            [product_id, total],
        )
    }

    #[test]
    fn preparing_twice_keeps_records() {
        let mut conn = database_with_product();
        prepare(&mut conn).unwrap();
        let count: i64 = conn
            .query_row("SELECT count(*) FROM products", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 1);
    }

    #[test]
    fn rejects_duplicate_product_name_in_any_case() {
        let conn = database_with_product();
        let result = conn.execute(
            "INSERT INTO products (name, price, owner_name) VALUES ('BIRYANI', 1, 'Ali')",
            [],
        );
        assert!(result.is_err());
    }

    #[test]
    fn accepts_a_correct_order_only() {
        let conn = database_with_product();
        assert!(add_order(&conn, 1, 999).is_err(), "wrong total");
        assert!(add_order(&conn, 42, 50000).is_err(), "unknown product");
        assert!(add_order(&conn, 1, 50000).is_ok());
    }

    #[test]
    fn delivery_requires_matching_profit() {
        let conn = database_with_product();
        add_order(&conn, 1, 50000).unwrap();
        let deliver = |profit: i64| {
            conn.execute(
                "UPDATE orders SET status = 'DELIVERED', expense = 20000, profit = ?1,
                     delivered_at = '2026-12-30T10:00:00.000Z'",
                [profit],
            )
        };
        assert!(deliver(1).is_err());
        assert!(deliver(30000).is_ok());
    }
}
