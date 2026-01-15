use std::path::Path;
use lancedb::connect;
use lancedb::connection::Connection;
use lancedb::query::{ExecutableQuery, QueryBase};
use arrow_array::{RecordBatch, RecordBatchIterator, FixedSizeListArray, StringArray, Float32Array};
use arrow_array::types::Float32Type;
use arrow_schema::{DataType, Field, Schema};
use std::sync::Arc;
use anyhow::{Result, anyhow};
use futures::TryStreamExt;

pub const TABLE_NAME: &str = "documents";
pub const DIMENSION: i32 = 384; // AllMiniLmL6V2

pub async fn init(path: &Path) -> Result<Connection> {
    let uri = path.to_str().unwrap();
    let db = connect(uri).execute().await?;
    Ok(db)
}

pub async fn add_embeddings(
    conn: &Connection, 
    table_name: &str, 
    texts: Vec<String>, 
    embeddings: Vec<Vec<f32>>
) -> Result<()> {
    if texts.len() != embeddings.len() {
        return Err(anyhow!("Texts and embeddings length mismatch"));
    }
    let total_rows = texts.len();
    if total_rows == 0 { return Ok(()); }

    // Define Schema
    let schema = Arc::new(Schema::new(vec![
        Field::new("text", DataType::Utf8, false),
        Field::new("vector", DataType::FixedSizeList(
            Arc::new(Field::new("item", DataType::Float32, true)),
            DIMENSION
        ), false),
    ]));

    // Construct Arrow Arrays
    // 1. Strings
    let text_array = StringArray::from(texts);

    // 2. Vectors (Flattened Float32 + Offset/Size)
    // LanceDB expects FixedSizeList
    let flattened_values: Vec<f32> = embeddings.iter().flat_map(|v| v.clone()).collect();
    let value_data = Float32Array::from(flattened_values);
    
    // FixedSizeListArray needs (Field, size, values, nulls)
    let list_array = FixedSizeListArray::try_new(
        Arc::new(Field::new("item", DataType::Float32, true)),
        DIMENSION,
        Arc::new(value_data),
        None
    )?;

    // Create RecordBatch
    let batch = RecordBatch::try_new(
        schema.clone(),
        vec![Arc::new(text_array), Arc::new(list_array)],
    )?;

    let batches = RecordBatchIterator::new(vec![Ok(batch)], schema.clone());

    // Create or Open Table
    let table_exists = conn.table_names().execute().await?.contains(&table_name.to_string());

    
    if table_exists {
        let tbl = conn.open_table(table_name).execute().await?;
        tbl.add(batches).execute().await?;
    } else {
        conn.create_table(table_name, batches).execute().await?;
    }
    
    Ok(())
}

pub async fn search_embeddings(
    conn: &Connection,
    table_name: &str,
    query_vector: Vec<f32>,
    limit: usize,
) -> Result<Vec<(String, f32)>> {
    let tbl = conn.open_table(table_name).execute().await?;
    
    // Search
    let results = tbl.query()
        .nearest_to(query_vector)?
        .limit(limit)
        .execute()
        .await?;

    let mut docs = Vec::new();
    
    // Collect results (stream of RecordBatch)
    let batches: Vec<RecordBatch> = results.try_collect().await?;
    
    for batch in batches {
        let text_col = batch.column_by_name("text").unwrap().as_any().downcast_ref::<StringArray>().unwrap();
        // Distance column is usually "_distance"
        let dist_col = batch.column_by_name("_distance"); 
        
        // If dist_col exists, define iterator. Otherwise assume 0.0
        
        for i in 0..batch.num_rows() {
            let text = text_col.value(i).to_string();
            let dist = if let Some(d) = dist_col {
                d.as_any().downcast_ref::<Float32Array>().unwrap().value(i)
            } else {
                0.0
            };
            docs.push((text, dist));
        }
    }

    Ok(docs)
}

