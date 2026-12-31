mod backup;
mod db;
mod files;
mod invoicing;
mod orders;
mod products;
mod records;
mod reports;

use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            app.manage(backup::PendingRestore::default());
            let data_dir = app.path().app_data_dir()?;
            match db::open(&data_dir) {
                Ok(db) => {
                    app.manage(db);
                }
                Err(error) => report_and_exit(app.handle(), &error.to_string()),
            }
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
            records::list_records,
            records::export_csv,
            backup::save_backup,
            backup::choose_backup,
            backup::restore_backup,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Mama Kitchen");
}

/// Tells the user why the app cannot start, instead of closing silently.
fn report_and_exit(app: &AppHandle, problem: &str) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
    let handle = app.clone();
    app.dialog()
        .message(format!(
            "Your records could not be opened, so the app will close. \
             Nothing has been deleted.\n\nDetails: {problem}"
        ))
        .title("Mama Kitchen")
        .kind(MessageDialogKind::Error)
        .show(move |_| handle.exit(1));
}
