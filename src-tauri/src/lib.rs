use tauri::Manager;

mod commands;
mod db;
mod ml;
mod gemini;
mod llm;
pub mod ingestion;
pub mod fs_watcher;






#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_sql::Builder::default().build())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::greet,
            commands::test_embedding,
            commands::search,
            commands::chat,
            commands::export_kb,
            commands::import_kb
        ])


        .setup(|app| {
            let app_handle = app.handle().clone();
             // Initialize ML model
            let state = ml::embedding::MessagingState::new().expect("Failed to link ML model");
            app.manage(state);

            tauri::async_runtime::spawn(async move {
                match db::Database::init(&app_handle).await {
                    Ok(db) => {
                         app_handle.manage(db);
                         
                         // Start watcher AFTER db is managed
                        let path = app_handle.path().app_data_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
                        let _ = std::fs::create_dir_all(&path);
                        
                        println!("\n\n================================================================");
                        println!("   WATCHED DIRECTORY: {:?}", path);
                        println!("   Drop files here to ingest them into Cognit.");
                        println!("================================================================\n\n");
                        
                        if let Err(e) = fs_watcher::init(&app_handle, &path) {
                            eprintln!("Watcher init failed: {:?}", e);
                        }

                    },
                    Err(e) => eprintln!("Database initialization failed: {:?}", e),
                }
            });


            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
