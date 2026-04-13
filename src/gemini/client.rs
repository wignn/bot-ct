use reqwest::Client;
use tracing::{debug, warn};

use crate::config::GeminiConfig;
use super::error::GeminiError;
use super::types::*;

/// Base URL for the Gemini REST API.
const GEMINI_API_BASE: &str = "https://generativelanguage.googleapis.com/v1beta/models";

/// HTTP client wrapper for the Google Gemini API.
#[derive(Clone)]
pub struct GeminiClient {
    http: Client,
    api_key: String,
    config: GeminiConfig,
}

impl GeminiClient {
    /// Create a new Gemini client.
    pub fn new(api_key: String, config: GeminiConfig) -> Self {
        let http = Client::builder()
            .timeout(std::time::Duration::from_secs(60))
            .build()
            .expect("Failed to build HTTP client");

        Self { http, api_key, config }
    }

    /// Send a single-shot prompt (no conversation history).
    pub async fn generate(&self, prompt: &str) -> Result<String, GeminiError> {
        let contents = vec![Content::user(prompt)];
        self.send_request(contents).await
    }

    /// Send a multi-turn conversation to the API.
    pub async fn chat(&self, history: Vec<Content>) -> Result<String, GeminiError> {
        self.send_request(history).await
    }

    /// Internal: build and send the request with retry logic.
    async fn send_request(&self, contents: Vec<Content>) -> Result<String, GeminiError> {
        let request = GeminiRequest {
            contents,
            system_instruction: Some(Content::system(&self.config.system_instruction)),
            generation_config: Some(GenerationConfig {
                max_output_tokens: Some(self.config.max_tokens),
                temperature: Some(self.config.temperature),
                top_p: Some(self.config.top_p),
            }),
        };

        let url = format!(
            "{}/{}:generateContent?key={}",
            GEMINI_API_BASE,
            self.config.model,
            self.api_key,
        );

        // First attempt
        match self.do_request(&url, &request).await {
            Ok(text) => return Ok(text),
            Err(GeminiError::RateLimited) => {
                warn!("Rate limited on first attempt, retrying after 2s...");
                tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            }
            Err(GeminiError::Network(_)) => {
                warn!("Network error on first attempt, retrying after 1s...");
                tokio::time::sleep(std::time::Duration::from_secs(1)).await;
            }
            Err(e) => return Err(e),
        }

        // Retry once
        self.do_request(&url, &request).await
    }

    /// Execute a single HTTP request to the Gemini API.
    async fn do_request(&self, url: &str, request: &GeminiRequest) -> Result<String, GeminiError> {
        debug!("Sending request to Gemini API");

        let response = self.http
            .post(url)
            .header("Content-Type", "application/json")
            .json(request)
            .send()
            .await?;

        let status = response.status();

        if status == reqwest::StatusCode::TOO_MANY_REQUESTS {
            return Err(GeminiError::RateLimited);
        }

        let body = response.text().await?;

        if !status.is_success() {
            // Try to parse structured error
            if let Ok(api_err) = serde_json::from_str::<GeminiApiError>(&body) {
                return Err(GeminiError::Api {
                    code: api_err.error.code,
                    message: api_err.error.message,
                });
            }
            return Err(GeminiError::Api {
                code: status.as_u16(),
                message: format!("HTTP {}: {}", status, body),
            });
        }

        let gemini_response: GeminiResponse = serde_json::from_str(&body)
            .map_err(|e| GeminiError::Parse(format!("{}: {}", e, &body[..body.len().min(200)])))?;

        // Check for safety blocking
        if gemini_response.is_blocked() {
            let reason = gemini_response
                .prompt_feedback
                .and_then(|f| f.block_reason)
                .unwrap_or_else(|| "Unknown".to_string());
            return Err(GeminiError::Blocked { reason });
        }

        gemini_response
            .text()
            .ok_or(GeminiError::EmptyResponse)
    }
}
