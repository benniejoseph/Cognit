use notify::{RecursiveMode, Watcher};
use notify_debouncer_full::{new_debouncer, DebouncedEvent};
use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;
use tauri::{AppHandle, Manager};
use crate::ingestion::Ingestor;
use crate::ml::embedding::MessagingState;
use crate::db::Database;
use crate::db::transaction::TransactionManager;

pub fn init(app: &AppHandle, path: &Path) -> anyhow::Result<()> {
    let path_buf = path.to_path_buf();
    let app_handle = app.clone();

    // Spawn a blocking thread for the watcher (notify is sync)
    std::thread::spawn(move || {
        let (tx, rx) = mpsc::channel();
        
        let mut debouncer = match new_debouncer(Duration::from_secs(2), None, tx) {
            Ok(d) => d,
            Err(e) => {
                eprintln!("Failed to create debouncer: {:?}", e);
                return;
            }
        };

        if let Err(e) = debouncer.watcher().watch(&path_buf, RecursiveMode::Recursive) {
             eprintln!("Failed to watch path: {:?}", e);
             return;
        }

        for result in rx {
            match result {
                Ok(events) => {
                    for event in events {
                        // Handle event in async runtime to access DB
                        let app = app_handle.clone();
                        tauri::async_runtime::spawn(async move {
                            process_event(&app, event).await;
                        });
                    }
                },
                Err(e) => eprintln!("Watch error: {:?}", e),
            }
        }
    });

    Ok(())
}

async fn process_event(app: &AppHandle, event: DebouncedEvent) {
    // Filter interesting events
    // notify-debouncer-full events have .kind, but it's often Any.
    // We just check the paths.
    
    for path in event.paths.clone() {

        if !path.exists() { continue; } // Deleted file
        
        println!("Processing file: {:?}", path);

        // 1. Ingest (Read + Chunk)
        let chunks = match Ingestor::process_file(&path) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("Ingestion error: {:?}", e);
                return;
            }
        };

        if chunks.is_empty() { return; }

        // 2. Hash
        let hash = match Ingestor::calculate_hash(&path) {
            Ok(h) => h,
            Err(_) => "unknown".to_string(), 
        };

        // 3. Database Check
        let db_state = app.state::<Database>();
        let tm = TransactionManager::new(&db_state.pool);
        
        match tm.file_needs_processing(&path, &hash).await {
            Ok(true) => {
                println!("File needs processing: {:?}", path);
                
                // 4. Embed
                let ml_state = app.state::<MessagingState>();
                
                // Collect text from chunks
                let texts: Vec<String> = chunks.iter().map(|c| c.content.clone()).collect();
                let txt_refs: Vec<&str> = texts.iter().map(|s| s.as_str()).collect();

                let embeddings = {
                    let model = ml_state.model.lock().expect("Failed to lock model");
                     match model.embed(txt_refs, None) {
                        Ok(e) => e,
                        Err(e) => {
                            eprintln!("Embedding error: {:?}", e);
                            return;
                        }
                    }
                };


                println!("Generated {} embeddings", embeddings.len());

                // 5. Store (LanceDB + SQLite)
                let table_name = "documents";
                if let Err(e) = crate::db::vector::add_embeddings(
                    &db_state.vector_conn,
                    table_name,
                    texts,
                    embeddings
                ).await {
                     eprintln!("LanceDB Error: {:?}", e);
                     return;
                }
                
                if let Err(e) = tm.register_file(&path, &hash).await {
                    eprintln!("DB Register error: {:?}", e);
                }

            },
            Ok(false) => println!("Skipping (unchanged): {:?}", path),
            Err(e) => eprintln!("DB Check error: {:?}", e),
        }
    }
}

