mod db;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            app.manage(db::open(&data_dir)?);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Mama Kitchen");
}
