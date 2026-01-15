use tauri::State;
use crate::db::Database;
use crate::ml::embedding::MessagingState;
use crate::db::vector::search_embeddings;

#[tauri::command]
pub fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[derive(serde::Serialize)]
pub struct SearchResult {
    text: String,
    score: f32,
}

#[tauri::command]
pub async fn search(
    query: String,
    db_state: State<'_, Database>,
    ml_state: State<'_, MessagingState>
) -> Result<Vec<SearchResult>, String> {
    
    // 1. Embed Query
    let query_embedding = {
        let model = ml_state.model.lock().map_err(|_| "Failed to lock model".to_string())?;
        let texts = vec![query.as_str()];
        match model.embed(texts, None) {
             Ok(emb) => {
                 if emb.is_empty() { return Err("No embedding generated".into()); }
                 emb[0].clone()
             },
             Err(e) => return Err(format!("Embedding failed: {:?}", e)),
        }
    };


    // 2. Search
    match search_embeddings(&db_state.vector_conn, "documents", query_embedding, 5).await {
        Ok(results) => {
            Ok(results.into_iter().map(|(text, score)| SearchResult { text, score }).collect())
        },
        Err(e) => Err(format!("Search failed: {:?}", e)),
    }
}

#[tauri::command]
pub async fn test_embedding(state: State<'_, MessagingState>, text: String) -> Result<String, String> {
    let model = state.model.lock().map_err(|_| "Failed to lock model".to_string())?;
    let texts = vec![text.as_str()];
    let embeddings = model.embed(texts, None).map_err(|e| e.to_string())?;

    Ok(format!("Generated embedding with len: {}", embeddings[0].len()))
}

#[derive(serde::Serialize)]
pub struct ChatResponse {
    pub answer: String,
    pub sources: Vec<String>,
}

#[tauri::command]
pub async fn chat(
    query: String,
    api_key: String,
    provider: String, // "gemini", "openai", "claude"
    db_state: State<'_, Database>,
    ml_state: State<'_, MessagingState>
) -> Result<ChatResponse, String> {
    
    // Parse provider
    let llm_provider = match provider.to_lowercase().as_str() {
        "openai" => crate::llm::LLMProvider::OpenAI,
        "claude" => crate::llm::LLMProvider::Claude,
        _ => crate::llm::LLMProvider::Gemini,
    };
    
    // 1. Embed query and search for relevant documents
    let query_embedding = {
        let model = ml_state.model.lock().map_err(|_| "Failed to lock model".to_string())?;
        let texts = vec![query.as_str()];
        match model.embed(texts, None) {
             Ok(emb) => {
                 if emb.is_empty() { return Err("No embedding generated".into()); }
                 emb[0].clone()
             },
             Err(e) => return Err(format!("Embedding failed: {:?}", e)),
        }
    };

    // 2. Get top relevant chunks
    let search_results = search_embeddings(&db_state.vector_conn, "documents", query_embedding, 5)
        .await
        .map_err(|e| format!("Search failed: {:?}", e))?;
    
    let context_chunks: Vec<String> = search_results.iter().map(|(text, _)| text.clone()).collect();
    let sources: Vec<String> = context_chunks.iter().take(3).map(|s| s.chars().take(100).collect::<String>() + "...").collect();
    
    // 3. Build RAG prompt
    let prompt = crate::llm::build_rag_prompt(&query, context_chunks);
    
    // 4. Call LLM
    let answer = crate::llm::generate(llm_provider, &api_key, &prompt).await?;
    
    Ok(ChatResponse { answer, sources })
}

// ============================================
// Export/Import Knowledge Base
// ============================================

use std::fs::File;
use std::io::{Read, Write};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;
use tauri::Manager;

#[tauri::command]
pub async fn export_kb(app_handle: tauri::AppHandle, export_path: String) -> Result<String, String> {
    let app_data = app_handle.path().app_data_dir()
        .map_err(|e| format!("Failed to get app data dir: {}", e))?;
    
    let zip_file = File::create(&export_path)
        .map_err(|e| format!("Failed to create zip: {}", e))?;
    
    let mut zip = ZipWriter::new(zip_file);
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    
    // Add cognit.db
    let db_path = app_data.join("cognit.db");
    if db_path.exists() {
        let mut file = File::open(&db_path).map_err(|e| format!("Failed to open db: {}", e))?;
        let mut buffer = Vec::new();
        file.read_to_end(&mut buffer).map_err(|e| format!("Failed to read db: {}", e))?;
        zip.start_file("cognit.db", options).map_err(|e| format!("Zip error: {}", e))?;
        zip.write_all(&buffer).map_err(|e| format!("Write error: {}", e))?;
    }
    
    // Add vectors directory
    let vectors_path = app_data.join("vectors");
    if vectors_path.exists() && vectors_path.is_dir() {
        add_dir_to_zip(&mut zip, &vectors_path, "vectors", options)?;
    }
    
    zip.finish().map_err(|e| format!("Failed to finish zip: {}", e))?;
    
    Ok(format!("Exported to {}", export_path))
}

fn add_dir_to_zip(zip: &mut ZipWriter<File>, dir: &std::path::Path, prefix: &str, options: SimpleFileOptions) -> Result<(), String> {
    for entry in std::fs::read_dir(dir).map_err(|e| format!("Read dir error: {}", e))? {
        let entry = entry.map_err(|e| format!("Entry error: {}", e))?;
        let path = entry.path();
        let name = format!("{}/{}", prefix, path.file_name().unwrap().to_string_lossy());
        
        if path.is_file() {
            let mut file = File::open(&path).map_err(|e| format!("Open error: {}", e))?;
            let mut buffer = Vec::new();
            file.read_to_end(&mut buffer).map_err(|e| format!("Read error: {}", e))?;
            zip.start_file(&name, options).map_err(|e| format!("Zip error: {}", e))?;
            zip.write_all(&buffer).map_err(|e| format!("Write error: {}", e))?;
        } else if path.is_dir() {
            add_dir_to_zip(zip, &path, &name, options)?;
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn import_kb(app_handle: tauri::AppHandle, import_path: String) -> Result<String, String> {
    let app_data = app_handle.path().app_data_dir()
        .map_err(|e| format!("Failed to get app data dir: {}", e))?;
    
    let file = File::open(&import_path)
        .map_err(|e| format!("Failed to open zip: {}", e))?;
    
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|e| format!("Invalid zip: {}", e))?;
    
    for i in 0..archive.len() {
        let mut file = archive.by_index(i).map_err(|e| format!("Zip error: {}", e))?;
        let out_path = app_data.join(file.name());
        
        if file.is_dir() {
            std::fs::create_dir_all(&out_path).map_err(|e| format!("Dir error: {}", e))?;
        } else {
            if let Some(parent) = out_path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| format!("Dir error: {}", e))?;
            }
            let mut out_file = File::create(&out_path).map_err(|e| format!("Create error: {}", e))?;
            std::io::copy(&mut file, &mut out_file).map_err(|e| format!("Copy error: {}", e))?;
        }
    }
    
    Ok("Import complete. Restart app to load data.".to_string())
}
