use std::path::Path;
use std::fs;
use text_splitter::TextSplitter;
use anyhow::Result;
use sha2::Digest;
use lopdf::Document;

#[derive(Debug, Clone)]
pub struct ProcessedChunk {
    pub content: String,
    pub page_number: Option<usize>,
    pub chunk_index: usize,
}

pub struct Ingestor;

impl Ingestor {
    pub fn process_file<P: AsRef<Path>>(path: P) -> Result<Vec<ProcessedChunk>> {
        let path = path.as_ref();
        let extension = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        
        let raw_text = match extension.as_str() {
            "pdf" => Self::extract_pdf(path)?,
            "md" | "txt" | "rs" | "js" | "ts" | "json" | "py" | "html" | "css" => {
                fs::read_to_string(path)?
            },
            _ => return Ok(vec![]),
        };

        if raw_text.trim().is_empty() {
            return Ok(vec![]);
        }

        let chunks = Self::chunk_text(&raw_text);
        Ok(chunks)
    }

    pub fn calculate_hash(path: &Path) -> Result<String> {
        let mut file = fs::File::open(path)?;
        let mut hasher = sha2::Sha256::new();
        std::io::copy(&mut file, &mut hasher)?;
        let hash = hasher.finalize();
        Ok(hex::encode(hash))
    }

    fn extract_pdf(path: &Path) -> Result<String> {
        let doc = Document::load(path)?;
        let mut text = String::new();
        
        let pages = doc.get_pages();
        for (page_num, _) in pages {
            if let Ok(page_text) = doc.extract_text(&[page_num]) {
                text.push_str(&page_text);
                text.push('\n');
            }
        }
        
        Ok(text)
    }

    fn chunk_text(text: &str) -> Vec<ProcessedChunk> {
        let splitter = TextSplitter::new(1000);

        let chunks = splitter.chunks(text)
            .enumerate()
            .map(|(i, chunk)| ProcessedChunk {
                content: chunk.to_string(),
                page_number: None,
                chunk_index: i,
            })
            .collect();
            
        chunks
    }
}
