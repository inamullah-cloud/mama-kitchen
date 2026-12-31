use crate::{db::Db, files, orders::database_error};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::{fs, sync::Mutex};
use tauri::{AppHandle, Manager, State};

const APP_NAME: &str = "mama-kitchen";
const FORMAT: u32 = 1;
const MAX_FILE_BYTES: u64 = 50 * 1024 * 1024;
const MAX_PRICE: i64 = 1_000_000_000;
const MAX_COUNT: i64 = 1000;
const MAX_EXPENSE: i64 = 1_000_000_000_000;

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Product {
    id: i64,
    name: String,
    price: i64,
    owner_name: String,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Order {
    id: i64,
    order_number: i64,
    product_id: i64,
    product_name_snapshot: String,
    product_price_snapshot: i64,
    owner_name_snapshot: String,
    count: i64,
    total_sale: i64,
    customer_name: Option<String>,
    phone: Option<String>,
    address: Option<String>,
    notes: Option<String>,
    status: String,
    expense: Option<i64>,
    profit: Option<i64>,
    created_at: String,
    delivered_at: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Backup {
    app: String,
    format: u32,
    exported_at: String,
    products: Vec<Product>,
    orders: Vec<Order>,
}

/// A checked backup waiting for the user to confirm.
#[derive(Default)]
pub struct PendingRestore(Mutex<Option<Backup>>);

fn read_products(conn: &Connection) -> rusqlite::Result<Vec<Product>> {
    let mut statement = conn.prepare(
        "SELECT id, name, price, owner_name, created_at, updated_at, deleted_at
         FROM products ORDER BY id",
    )?;
    let rows = statement.query_map([], |r| {
        Ok(Product {
            id: r.get(0)?,
            name: r.get(1)?,
            price: r.get(2)?,
            owner_name: r.get(3)?,
            created_at: r.get(4)?,
            updated_at: r.get(5)?,
            deleted_at: r.get(6)?,
        })
    })?;
    rows.collect()
}

fn read_orders(conn: &Connection) -> rusqlite::Result<Vec<Order>> {
    let mut statement = conn.prepare(
        "SELECT id, order_number, product_id, product_name_snapshot,
             product_price_snapshot, owner_name_snapshot, count, total_sale,
             customer_name, phone, address, notes, status, expense, profit,
             created_at, delivered_at
         FROM orders ORDER BY id",
    )?;
    let rows = statement.query_map([], |r| {
        Ok(Order {
            id: r.get(0)?,
            order_number: r.get(1)?,
            product_id: r.get(2)?,
            product_name_snapshot: r.get(3)?,
            product_price_snapshot: r.get(4)?,
            owner_name_snapshot: r.get(5)?,
            count: r.get(6)?,
            total_sale: r.get(7)?,
            customer_name: r.get(8)?,
            phone: r.get(9)?,
            address: r.get(10)?,
            notes: r.get(11)?,
            status: r.get(12)?,
            expense: r.get(13)?,
            profit: r.get(14)?,
            created_at: r.get(15)?,
            delivered_at: r.get(16)?,
        })
    })?;
    rows.collect()
}

fn export(conn: &Connection) -> Result<Backup, String> {
    let exported_at = conn
        .query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ', 'now')", [], |r| r.get(0))
        .map_err(database_error)?;
    Ok(Backup {
        app: APP_NAME.into(),
        format: FORMAT,
        exported_at,
        products: read_products(conn).map_err(database_error)?,
        orders: read_orders(conn).map_err(database_error)?,
    })
}

fn to_json(backup: &Backup) -> Result<String, String> {
    serde_json::to_string_pretty(backup).map_err(|error| error.to_string())
}

fn insert_all(conn: &Connection, backup: &Backup) -> rusqlite::Result<()> {
    for p in &backup.products {
        conn.execute(
            "INSERT INTO products (id, name, price, owner_name, created_at,
                 updated_at, deleted_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![p.id, p.name, p.price, p.owner_name, p.created_at,
                p.updated_at, p.deleted_at],
        )?;
    }
    for o in &backup.orders {
        conn.execute(
            "INSERT INTO orders (id, order_number, product_id, product_name_snapshot,
                 product_price_snapshot, owner_name_snapshot, count, total_sale,
                 customer_name, phone, address, notes, status, expense, profit,
                 created_at, delivered_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14,
                 ?15, ?16, ?17)",
            params![o.id, o.order_number, o.product_id, o.product_name_snapshot,
                o.product_price_snapshot, o.owner_name_snapshot, o.count, o.total_sale,
                o.customer_name, o.phone, o.address, o.notes, o.status, o.expense,
                o.profit, o.created_at, o.delivered_at],
        )?;
    }
    Ok(())
}

/// Replaces every record in one transaction: all of it succeeds, or nothing changes.
fn replace(conn: &mut Connection, backup: &Backup) -> Result<(), String> {
    let tx = conn.transaction().map_err(database_error)?;
    tx.execute_batch("DELETE FROM orders; DELETE FROM products;")
        .and_then(|()| insert_all(&tx, backup))
        .map_err(database_error)?;
    tx.commit().map_err(database_error)
}

fn is_time(conn: &Connection, value: &str) -> bool {
    conn.query_row("SELECT julianday(?1) IS NOT NULL", [value], |r| r.get(0))
        .unwrap_or(false)
}

/// Parses a backup and proves it loads into an empty copy of the real database.
fn check(json: &str) -> Result<Backup, String> {
    const BAD: &str = "This is not a valid Mama Kitchen backup. Nothing was changed.";
    let backup: Backup = serde_json::from_str(json).map_err(|_| BAD)?;
    if backup.app != APP_NAME || backup.format != FORMAT {
        return Err(BAD.into());
    }
    let amounts_ok = backup.products.iter().all(|p| p.price <= MAX_PRICE)
        && backup.orders.iter().all(|o| {
            o.product_price_snapshot <= MAX_PRICE
                && o.count <= MAX_COUNT
                && o.expense.is_none_or(|e| e <= MAX_EXPENSE)
        });
    if !amounts_ok {
        return Err(BAD.into());
    }
    let mut trial = Connection::open_in_memory().map_err(database_error)?;
    crate::db::prepare(&mut trial).map_err(|error| error.to_string())?;
    replace(&mut trial, &backup).map_err(|_| BAD)?;
    let times = backup
        .products
        .iter()
        .flat_map(|p| [Some(&p.created_at), Some(&p.updated_at), p.deleted_at.as_ref()])
        .chain(
            backup
                .orders
                .iter()
                .flat_map(|o| [Some(&o.created_at), o.delivered_at.as_ref()]),
        );
    if !times.flatten().all(|value| is_time(&trial, value)) {
        return Err(BAD.into());
    }
    Ok(backup)
}

/// Returns false when the user cancels.
#[tauri::command]
pub async fn save_backup(app: AppHandle) -> Result<bool, String> {
    let backup = app.state::<Db>().run(|conn| export(conn))?;
    let day = backup.exported_at.get(..10).unwrap_or("today");
    let name = format!("mama-kitchen-backup-{day}.json");
    let Some(path) = files::ask_save_path(&app, &name, "json") else {
        return Ok(false);
    };
    files::write_safely(&path, &to_json(&backup)?)?;
    Ok(true)
}

#[derive(Serialize)]
pub struct Found {
    products: usize,
    orders: usize,
}

/// Step 1 of restoring: pick and check a file. Nothing is changed yet.
#[tauri::command]
pub async fn choose_backup(app: AppHandle) -> Result<Option<Found>, String> {
    let Some(path) = files::ask_open_path(&app, "json") else {
        return Ok(None);
    };
    let size = fs::metadata(&path).map_err(|e| e.to_string())?.len();
    if size > MAX_FILE_BYTES {
        return Err("This file is too large to be a backup.".into());
    }
    let json = fs::read_to_string(&path).map_err(|_| "The file could not be read.")?;
    let backup = check(&json)?;
    let found = Found {
        products: backup.products.len(),
        orders: backup.orders.len(),
    };
    let pending = app.state::<PendingRestore>();
    *pending.0.lock().map_err(|e| e.to_string())? = Some(backup);
    Ok(Some(found))
}

/// Step 2: keep a safety copy of the current records, then replace them.
#[tauri::command]
pub fn restore_backup(
    app: AppHandle,
    db: State<Db>,
    pending: State<PendingRestore>,
) -> Result<(), String> {
    let backup = pending
        .0
        .lock()
        .map_err(|e| e.to_string())?
        .take()
        .ok_or("Choose the backup file again.")?;
    let folder = app.path().app_data_dir().map_err(|e| e.to_string())?;
    db.run(|conn| {
        let current = export(conn)?;
        let stamp = current.exported_at.replace([':', '.'], "-");
        let safety = folder.join(format!("before-restore-{stamp}.json"));
        files::write_safely(&safety, &to_json(&current)?)?;
        replace(conn, &backup)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn database() -> Connection {
        let mut conn = Connection::open_in_memory().unwrap();
        crate::db::prepare(&mut conn).unwrap();
        conn
    }

    fn sample() -> Connection {
        let conn = database();
        conn.execute_batch(
            "INSERT INTO products (name, price, owner_name) VALUES ('Zarda', 100, 'Ali');
             INSERT INTO orders (order_number, product_id, product_name_snapshot,
                 product_price_snapshot, owner_name_snapshot, count, total_sale)
             VALUES (7, 1, 'Zarda', 100, 'Ali', 2, 200);",
        )
        .unwrap();
        conn
    }

    #[test]
    fn restoring_brings_back_the_same_records() {
        let original = export(&sample()).unwrap();
        let checked = check(&to_json(&original).unwrap()).unwrap();
        let mut target = database();
        replace(&mut target, &checked).unwrap();
        let restored = export(&target).unwrap();
        assert_eq!(restored.products, original.products);
        assert_eq!(restored.orders, original.orders);
    }

    #[test]
    fn rejects_damaged_or_foreign_files() {
        let good = to_json(&export(&sample()).unwrap()).unwrap();
        assert!(check("{}").is_err());
        assert!(check(&good.replace("mama-kitchen", "other-app")).is_err());
        assert!(check(&good.replace("\"total_sale\": 200", "\"total_sale\": 999")).is_err());
        assert!(check(&good.replace("\"product_id\": 1", "\"product_id\": 5")).is_err());
    }

    #[test]
    fn a_failed_replace_keeps_the_old_records() {
        let mut target = sample();
        let mut broken = export(&sample()).unwrap();
        broken.orders[0].total_sale = 1;
        assert!(replace(&mut target, &broken).is_err());
        assert_eq!(export(&target).unwrap().orders.len(), 1);
    }
}
