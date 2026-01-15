use fastembed::{TextEmbedding, InitOptions, EmbeddingModel};
use std::sync::{Arc, Mutex};

pub struct MessagingState {
    pub model: Arc<Mutex<TextEmbedding>>,
}

impl MessagingState {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        // Use fastembed with AllMiniLmL6V2 model
        let model = TextEmbedding::try_new(
            InitOptions::new(EmbeddingModel::AllMiniLML6V2)
                .with_show_download_progress(true)
        )?;
            
        Ok(Self { model: Arc::new(Mutex::new(model)) })
    }
}
