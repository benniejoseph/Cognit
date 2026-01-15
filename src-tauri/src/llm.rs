use serde::{Deserialize, Serialize};

// ============================================
// LLM Provider Enum
// ============================================

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum LLMProvider {
    Gemini,
    OpenAI,
    Claude,
}

impl Default for LLMProvider {
    fn default() -> Self {
        LLMProvider::Gemini
    }
}

// ============================================
// Gemini API
// ============================================

const GEMINI_API_URL: &str = "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.0-flash:generateContent";

#[derive(Serialize)]
struct GeminiRequest {
    contents: Vec<GeminiContent>,
}

#[derive(Serialize)]
struct GeminiContent {
    parts: Vec<GeminiPart>,
}

#[derive(Serialize)]
struct GeminiPart {
    text: String,
}

#[derive(Deserialize)]
struct GeminiResponse {
    candidates: Option<Vec<GeminiCandidate>>,
}

#[derive(Deserialize)]
struct GeminiCandidate {
    content: GeminiCandidateContent,
}

#[derive(Deserialize)]
struct GeminiCandidateContent {
    parts: Vec<GeminiResponsePart>,
}

#[derive(Deserialize)]
struct GeminiResponsePart {
    text: String,
}

async fn call_gemini(api_key: &str, prompt: &str) -> Result<String, String> {
    let client = reqwest::Client::new();
    let request = GeminiRequest {
        contents: vec![GeminiContent {
            parts: vec![GeminiPart { text: prompt.to_string() }],
        }],
    };
    
    let url = format!("{}?key={}", GEMINI_API_URL, api_key);
    let response = client.post(&url).json(&request).send().await
        .map_err(|e| format!("Gemini request failed: {}", e))?;
    
    if !response.status().is_success() {
        return Err(format!("Gemini error: {}", response.status()));
    }
    
    let resp: GeminiResponse = response.json().await
        .map_err(|e| format!("Parse error: {}", e))?;
    
    resp.candidates
        .and_then(|c| c.into_iter().next())
        .and_then(|c| c.content.parts.into_iter().next())
        .map(|p| p.text)
        .ok_or_else(|| "No response".to_string())
}

// ============================================
// OpenAI API
// ============================================

const OPENAI_API_URL: &str = "https://api.openai.com/v1/chat/completions";

#[derive(Serialize)]
struct OpenAIRequest {
    model: String,
    messages: Vec<OpenAIMessage>,
}

#[derive(Serialize)]
struct OpenAIMessage {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct OpenAIResponse {
    choices: Option<Vec<OpenAIChoice>>,
}

#[derive(Deserialize)]
struct OpenAIChoice {
    message: OpenAIMessageResponse,
}

#[derive(Deserialize)]
struct OpenAIMessageResponse {
    content: String,
}

async fn call_openai(api_key: &str, prompt: &str) -> Result<String, String> {
    let client = reqwest::Client::new();
    let request = OpenAIRequest {
        model: "gpt-4o-mini".to_string(),
        messages: vec![OpenAIMessage {
            role: "user".to_string(),
            content: prompt.to_string(),
        }],
    };
    
    let response = client.post(OPENAI_API_URL)
        .header("Authorization", format!("Bearer {}", api_key))
        .json(&request)
        .send()
        .await
        .map_err(|e| format!("OpenAI request failed: {}", e))?;
    
    if !response.status().is_success() {
        return Err(format!("OpenAI error: {}", response.status()));
    }
    
    let resp: OpenAIResponse = response.json().await
        .map_err(|e| format!("Parse error: {}", e))?;
    
    resp.choices
        .and_then(|c| c.into_iter().next())
        .map(|c| c.message.content)
        .ok_or_else(|| "No response".to_string())
}

// ============================================
// Claude (Anthropic) API
// ============================================

const CLAUDE_API_URL: &str = "https://api.anthropic.com/v1/messages";

#[derive(Serialize)]
struct ClaudeRequest {
    model: String,
    max_tokens: u32,
    messages: Vec<ClaudeMessage>,
}

#[derive(Serialize)]
struct ClaudeMessage {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct ClaudeResponse {
    content: Option<Vec<ClaudeContent>>,
}

#[derive(Deserialize)]
struct ClaudeContent {
    text: String,
}

async fn call_claude(api_key: &str, prompt: &str) -> Result<String, String> {
    let client = reqwest::Client::new();
    let request = ClaudeRequest {
        model: "claude-3-5-sonnet-20241022".to_string(),
        max_tokens: 4096,
        messages: vec![ClaudeMessage {
            role: "user".to_string(),
            content: prompt.to_string(),
        }],
    };
    
    let response = client.post(CLAUDE_API_URL)
        .header("x-api-key", api_key)
        .header("anthropic-version", "2023-06-01")
        .header("content-type", "application/json")
        .json(&request)
        .send()
        .await
        .map_err(|e| format!("Claude request failed: {}", e))?;
    
    if !response.status().is_success() {
        return Err(format!("Claude error: {}", response.status()));
    }
    
    let resp: ClaudeResponse = response.json().await
        .map_err(|e| format!("Parse error: {}", e))?;
    
    resp.content
        .and_then(|c| c.into_iter().next())
        .map(|c| c.text)
        .ok_or_else(|| "No response".to_string())
}

// ============================================
// Unified Interface
// ============================================

pub async fn generate(provider: LLMProvider, api_key: &str, prompt: &str) -> Result<String, String> {
    match provider {
        LLMProvider::Gemini => call_gemini(api_key, prompt).await,
        LLMProvider::OpenAI => call_openai(api_key, prompt).await,
        LLMProvider::Claude => call_claude(api_key, prompt).await,
    }
}

pub fn build_rag_prompt(query: &str, context_chunks: Vec<String>) -> String {
    let context = context_chunks.join("\n\n---\n\n");
    
    format!(
        r#"You are Cognit, an intelligent AI assistant that helps users understand their documents.

Use the following context from the user's indexed documents to answer their question.
If the context doesn't contain relevant information, say so honestly.

## Context:
{context}

## Question:
{query}

## Answer:"#,
        context = context,
        query = query
    )
}
