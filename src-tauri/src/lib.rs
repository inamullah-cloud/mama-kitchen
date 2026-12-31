mod db;
mod invoicing;
mod orders;
mod products;
mod reports;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            app.manage(db::open(&data_dir)?);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            products::list_products,
            products::create_product,
            products::update_product,
            products::delete_product,
            orders::book_order,
            orders::list_pending_orders,
            invoicing::deliver_order,
            reports::daily_summary,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Mama Kitchen");
}
