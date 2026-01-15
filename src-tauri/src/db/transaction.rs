use sqlx::{Sqlite, Pool, Transaction};
use std::path::Path;
use anyhow::Result;
use chrono::Utc;

pub struct TransactionManager<'a> {
    pool: &'a Pool<Sqlite>,
}

impl<'a> TransactionManager<'a> {
    pub fn new(pool: &'a Pool<Sqlite>) -> Self {
        Self { pool }
    }

    pub async fn file_needs_processing(&self, path: &Path, current_hash: &str) -> Result<bool> {
        let path_str = path.to_str().unwrap_or("");
        
        let row: Option<(String,)> = sqlx::query_as(
            "SELECT content_hash FROM documents WHERE path = ?"
        )
        .bind(path_str)
        .fetch_optional(self.pool)
        .await?;

        match row {
            Some((stored_hash,)) => Ok(stored_hash != current_hash),
            None => Ok(true), // New file
        }
    }

    pub async fn register_file(&self, path: &Path, hash: &str) -> Result<()> {
        let path_str = path.to_str().unwrap_or("");
        let now = Utc::now();

        sqlx::query(
            "INSERT INTO documents (path, content_hash, last_modified, created_at) 
             VALUES (?, ?, ?, ?)
             ON CONFLICT(path) DO UPDATE SET 
                content_hash = excluded.content_hash,
                last_modified = excluded.last_modified"
        )
        .bind(path_str)
        .bind(hash)
        .bind(now)
        .bind(now)
        .execute(self.pool)
        .await?;

        Ok(())
    }
}
