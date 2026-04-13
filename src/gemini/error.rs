use thiserror::Error;

/// Errors that can occur when interacting with the Gemini API.
#[derive(Debug, Error)]
pub enum GeminiError {
    /// The API returned an error response.
    #[error("Gemini API error ({code}): {message}")]
    Api {
        code: u16,
        message: String,
    },

    /// A network-level error occurred.
    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),

    /// Failed to parse the API response.
    #[error("Failed to parse response: {0}")]
    Parse(String),

    /// The API rate limit was exceeded.
    #[error("Rate limited — please try again later")]
    RateLimited,

    /// The prompt was blocked by safety filters.
    #[error("Prompt blocked by safety filters: {reason}")]
    Blocked {
        reason: String,
    },

    /// The response contained no valid content.
    #[error("Empty response from Gemini — no candidates returned")]
    EmptyResponse,
}
