//! Core abstractions for vllm-launcher.
//!
//! Defines trait interfaces that can be implemented by different
//! backends to enable swapping implementations.

use thiserror::Error;

pub mod runtime;

pub use runtime::{Config, ContainerRuntime, ModelBackend, Selector};

pub mod types;
pub use types::{ModelProfile, SamplerConfig};

/// Core error types for vllm-launcher.
///
/// Represents various error conditions that can occur during
/// container lifecycle, configuration loading, or serialization.
#[derive(Debug, Error)]
pub enum CoreError {
    #[error("configuration error: {0}")]
    Config(String),
    #[error("model backend error: {0}")]
    Model(String),
    #[error("container runtime error: {0}")]
    Container(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("serialization error: {0}")]
    Serde(String),
}

pub type Result<T> = std::result::Result<T, CoreError>;

impl From<serde_json::Error> for CoreError {
    fn from(e: serde_json::Error) -> Self {
        CoreError::Serde(e.to_string())
    }
}

impl From<serde_yaml::Error> for CoreError {
    fn from(e: serde_yaml::Error) -> Self {
        CoreError::Serde(e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_core_error_display() {
        let err = CoreError::Config("test error".to_string());
        assert!(err.to_string().contains("test error"));

        let io_err = CoreError::Io(std::io::Error::new(std::io::ErrorKind::NotFound, "oops"));
        assert!(io_err.to_string().contains("oops"));
    }

    #[test]
    fn test_result_type_alias() {
        fn check_result() -> Result<i32> {
            Ok(42)
        }
        assert_eq!(check_result().unwrap(), 42);
    }

    #[test]
    fn test_core_error_from_serde_json() {
        let json_err = serde_json::from_str::<serde_json::Value>("invalid").unwrap_err();
        let core_err: CoreError = json_err.into();
        // Just verify conversion worked - error message varies by serde version
        assert!(!core_err.to_string().is_empty());
    }

    #[test]
    fn test_core_error_from_serde_yaml() {
        let yaml_err = serde_yaml::from_str::<serde_yaml::Value>(": :").unwrap_err();
        let core_err: CoreError = yaml_err.into();
        // Just verify conversion worked - error message varies by serde version
        assert!(!core_err.to_string().is_empty());
    }

    #[test]
    fn test_core_error_all_variants_display() {
        let config_err = CoreError::Config("config error".to_string());
        assert!(config_err.to_string().contains("configuration error"));

        let model_err = CoreError::Model("model error".to_string());
        assert!(model_err.to_string().contains("model backend error"));

        let container_err = CoreError::Container("container error".to_string());
        assert!(
            container_err
                .to_string()
                .contains("container runtime error")
        );

        let io_err = CoreError::Io(std::io::Error::new(std::io::ErrorKind::Other, "io error"));
        assert!(io_err.to_string().contains("IO error"));

        let serde_err = CoreError::Serde("serde error".to_string());
        assert!(serde_err.to_string().contains("serialization error"));
    }

    #[test]
    fn test_result_map() {
        let result = (Ok::<i32, CoreError>(1)).map(|v| v * 2);
        assert_eq!(result.unwrap(), 2);
    }

    #[test]
    fn test_result_and_then() {
        fn mul2(i: i32) -> Result<i32> {
            Ok(i * 2)
        }
        let result = Ok(1).and_then(mul2);
        assert_eq!(result.unwrap(), 2);
    }
}
