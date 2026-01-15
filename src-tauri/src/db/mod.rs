use tauri::{AppHandle, Manager};
use std::fs;
use std::path::PathBuf;
use sqlx::sqlite::{SqlitePool, SqlitePoolOptions};
use sqlx::{Pool, Sqlite};

pub mod vector;
pub mod transaction;

pub struct Database {
    pub pool: Pool<Sqlite>,
    pub vector_conn: lancedb::Connection,
}

impl Database {
    pub async fn init(app: &AppHandle) -> Result<Self, Box<dyn std::error::Error>> {
        let app_dir = app.path().app_data_dir()?;
        if !app_dir.exists() {
            fs::create_dir_all(&app_dir)?;
        }

        let sqlite_path = app_dir.join("cognit.db");
        let vector_path = app_dir.join("vectors");

        // SQLx
        let options = SqlitePoolOptions::new()
            .max_connections(5)
            .connect(&format!("sqlite:{}?mode=rwc", sqlite_path.to_str().unwrap()))
            .await?;

        // Run Init Migration
        let migration_sql = include_str!("../../migrations/20250109000000_init.sql");
        sqlx::query(migration_sql).execute(&options).await?;

        // LanceDB
        let vector_conn = vector::init(&vector_path).await?;

        Ok(Self { 
            pool: options,
            vector_conn
        })
    }
}
