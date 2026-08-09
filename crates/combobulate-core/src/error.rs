#[derive(Debug, thiserror::Error)]
pub enum CombobulateError {
    #[error("resolution error: {0}")]
    Resolution(String),
    #[error("planning error: {0}")]
    Planning(String),
    #[error("drift detection error: {0}")]
    Drift(String),
    #[error("configuration error: {0}")]
    Config(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}
