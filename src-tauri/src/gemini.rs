use serde::{Deserialize, Serialize};

const GEMINI_API_URL: &str = "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.0-flash:generateContent";

#[derive(Serialize)]
struct GeminiRequest {
    contents: Vec<Content>,
}

#[derive(Serialize)]
struct Content {
    parts: Vec<Part>,
}

#[derive(Serialize)]
struct Part {
    text: String,
}

#[derive(Deserialize)]
struct GeminiResponse {
    candidates: Option<Vec<Candidate>>,
    error: Option<GeminiError>,
}

#[derive(Deserialize)]
struct Candidate {
    content: CandidateContent,
}

#[derive(Deserialize)]
struct CandidateContent {
    parts: Vec<ResponsePart>,
}

#[derive(Deserialize)]
struct ResponsePart {
    text: String,
}

#[derive(Deserialize)]
struct GeminiError {
    message: String,
}

/// Call Gemini API with a prompt and return the response
pub async fn generate(api_key: &str, prompt: &str) -> Result<String, String> {
    let client = reqwest::Client::new();
    
    let request = GeminiRequest {
        contents: vec![Content {
            parts: vec![Part {
                text: prompt.to_string(),
            }],
        }],
    };
    
    let url = format!("{}?key={}", GEMINI_API_URL, api_key);
    
    let response = client
        .post(&url)
        .json(&request)
        .send()
        .await
        .map_err(|e| format!("Gemini request failed: {}", e))?;
    
    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        return Err(format!("Gemini returned error {}: {}", status, body));
    }
    
    let gemini_response: GeminiResponse = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse Gemini response: {}", e))?;
    
    if let Some(error) = gemini_response.error {
        return Err(format!("Gemini error: {}", error.message));
    }
    
    gemini_response
        .candidates
        .and_then(|c| c.into_iter().next())
        .and_then(|c| c.content.parts.into_iter().next())
        .map(|p| p.text)
        .ok_or_else(|| "No response from Gemini".to_string())
}

/// Build RAG prompt with context from retrieved documents
pub fn build_rag_prompt(query: &str, context_chunks: Vec<String>) -> String {
    let context = context_chunks.join("\n\n---\n\n");
    
    format!(
        r#"You are Cognit, an intelligent AI assistant that helps users understand their documents and notes.

Use the following context from the user's indexed documents to answer their question.
If the context doesn't contain relevant information, say so honestly but try to be helpful.

## Context from User's Documents:
{context}

## User Question:
{query}

## Your Answer:"#,
        context = context,
        query = query
    )
}
