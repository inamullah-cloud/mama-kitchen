use crate::{db::Db, files, orders::database_error};
use rusqlite::{Connection, Row};
use serde::Serialize;
use tauri::{AppHandle, Manager, State};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Record {
    order_number: i64,
    status: String,
    created_at: String,
    product_name: String,
    /// Money is in paisa.
    unit_price: i64,
    count: i64,
    owner_name: String,
    customer_name: Option<String>,
    phone: Option<String>,
    address: Option<String>,
    notes: Option<String>,
    total_sale: i64,
    expense: Option<i64>,
    profit: Option<i64>,
    delivered_at: Option<String>,
}

fn from_row(row: &Row) -> rusqlite::Result<Record> {
    Ok(Record {
        order_number: row.get(0)?,
        status: row.get(1)?,
        created_at: row.get(2)?,
        product_name: row.get(3)?,
        unit_price: row.get(4)?,
        count: row.get(5)?,
        owner_name: row.get(6)?,
        customer_name: row.get(7)?,
        phone: row.get(8)?,
        address: row.get(9)?,
        notes: row.get(10)?,
        total_sale: row.get(11)?,
        expense: row.get(12)?,
        profit: row.get(13)?,
        delivered_at: row.get(14)?,
    })
}

/// All orders, newest first. With `local_time`, dates are ready for a spreadsheet.
fn all(conn: &Connection, local_time: bool) -> Result<Vec<Record>, String> {
    let time = |column: &str| {
        if local_time {
            format!("strftime('%Y-%m-%d %H:%M', {column}, 'localtime')")
        } else {
            column.to_string()
        }
    };
    let sql = format!(
        "SELECT order_number, status, {}, product_name_snapshot,
             product_price_snapshot, count, owner_name_snapshot, customer_name,
             phone, address, notes, total_sale, expense, profit, {}
         FROM orders ORDER BY order_number DESC",
        time("created_at"),
        time("delivered_at"),
    );
    let mut statement = conn.prepare(&sql).map_err(database_error)?;
    let rows = statement.query_map([], from_row).map_err(database_error)?;
    rows.collect::<rusqlite::Result<_>>().map_err(database_error)
}

/// Typed text must never run as a spreadsheet formula.
fn text(value: &str) -> String {
    if value.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{value}")
    } else {
        value.to_string()
    }
}

/// Keeps the leading zero or plus sign that Excel would otherwise drop.
fn phone(value: &str) -> String {
    let is_number = value.chars().all(|c| c.is_ascii_digit() || " +-()".contains(c));
    if is_number && !value.is_empty() {
        format!("=\"{value}\"")
    } else {
        text(value)
    }
}

fn rupees(paisa: i64) -> String {
    let sign = if paisa < 0 { "-" } else { "" };
    let value = paisa.unsigned_abs();
    format!("{sign}{}.{:02}", value / 100, value % 100)
}

fn line(fields: &[String]) -> String {
    let quoted: Vec<_> = fields
        .iter()
        .map(|field| format!("\"{}\"", field.replace('"', "\"\"")))
        .collect();
    quoted.join(",") + "\r\n"
}

fn to_csv(records: &[Record]) -> String {
    let header = [
        "Order Number", "Status", "Booked", "Product", "Count", "Unit Price", "Owner",
        "Customer Name", "Phone", "Address", "Notes", "Sale", "Expense", "Profit",
        "Delivered",
    ];
    // The byte order mark tells Excel the file is UTF-8, so Urdu text stays readable.
    let mut csv = String::from("\u{feff}") + &line(&header.map(String::from));
    let optional = |value: &Option<String>| text(value.as_deref().unwrap_or(""));
    for r in records {
        csv += &line(&[
            r.order_number.to_string(),
            r.status.clone(),
            r.created_at.clone(),
            text(&r.product_name),
            r.count.to_string(),
            rupees(r.unit_price),
            text(&r.owner_name),
            optional(&r.customer_name),
            phone(r.phone.as_deref().unwrap_or("")),
            optional(&r.address),
            optional(&r.notes),
            rupees(r.total_sale),
            r.expense.map(rupees).unwrap_or_default(),
            r.profit.map(rupees).unwrap_or_default(),
            r.delivered_at.clone().unwrap_or_default(),
        ]);
    }
    csv
}

#[tauri::command]
pub fn list_records(db: State<Db>) -> Result<Vec<Record>, String> {
    db.run(|conn| all(conn, false))
}

/// Returns false when the user cancels.
#[tauri::command]
pub async fn export_csv(app: AppHandle) -> Result<bool, String> {
    let db = app.state::<Db>();
    let (csv, today) = db.run(|conn| {
        let today: String = conn
            .query_row("SELECT date('now', 'localtime')", [], |row| row.get(0))
            .map_err(database_error)?;
        Ok((to_csv(&all(conn, true)?), today))
    })?;
    let name = format!("mama-kitchen-orders-{today}.csv");
    let Some(path) = files::ask_save_path(&app, &name, "csv") else {
        return Ok(false);
    };
    files::write_safely(&path, &csv)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_is_safe_and_keeps_values() {
        let mut conn = Connection::open_in_memory().unwrap();
        crate::db::prepare(&mut conn).unwrap();
        conn.execute_batch(
            "INSERT INTO products (name, price, owner_name) VALUES ('Zarda', 15050, 'Ali');
             INSERT INTO orders (order_number, product_id, product_name_snapshot,
                 product_price_snapshot, owner_name_snapshot, count, total_sale,
                 customer_name, phone, notes, status, expense, profit, delivered_at)
             VALUES (1, 1, 'Zarda', 15050, 'Ali', 2, 30100, '=1+1', '03001234567',
                 'say \"hi\", ok', 'DELIVERED', 40000, -9900, '2026-12-30T12:00:00.000Z');",
        )
        .unwrap();
        let csv = to_csv(&all(&conn, true).unwrap());
        assert!(csv.starts_with('\u{feff}'));
        assert!(csv.contains("\"'=1+1\""));
        assert!(csv.contains("\"=\"\"03001234567\"\"\""));
        assert!(csv.contains("\"say \"\"hi\"\", ok\""));
        assert!(csv.contains("\"301.00\",\"400.00\",\"-99.00\""));
        assert_eq!(csv.matches("\r\n").count(), 2);
    }
}
