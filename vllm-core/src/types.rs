//! Shared types used across all crates.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Represents a single model profile configuration.
///
/// # Example
///
/// ```
/// use std::collections::HashMap;
/// use vllm_core::types::{ModelProfile, SamplerConfig};
///
/// let profile = ModelProfile {
///     display_name: "Llama 3".to_string(),
///     image: "meta/llama3:8b".to_string(),
///     served_name: "llama3".to_string(),
///     gpu_util: 0.9,
///     tensor_parallel: 2,
///     sampler_config: SamplerConfig {
///         temperature: 0.7,
///         top_p: 0.9,
///         top_k: 40,
///         repetition_penalty: 1.1,
///         frequency_penalty: 0.1,
///     },
///     extra_args: "--verbose".to_string(),
///     docker_image: None,
///     env: HashMap::new(),
/// };
///
/// assert_eq!(profile.tensor_parallel, 2);
/// assert!(profile.sampler_to_json().contains("temperature"));
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelProfile {
    pub display_name: String,
    pub image: String,
    pub served_name: String,
    pub gpu_util: f64,
    pub tensor_parallel: u32,
    pub sampler_config: SamplerConfig,
    pub extra_args: String,
    /// Optional Docker image override (falls back to global config when None).
    #[serde(default)]
    pub docker_image: Option<String>,
    /// Per-model environment variables passed to the container.
    #[serde(default)]
    pub env: HashMap<String, String>,
}

impl ModelProfile {
    /// Serialize the sampler configuration to JSON for passing to vLLM.
    pub fn sampler_to_json(&self) -> String {
        serde_json::to_string(&self.sampler_config).unwrap_or_default()
    }
}

/// Sampling configuration for text generation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SamplerConfig {
    pub temperature: f64,
    #[serde(rename = "top_p")]
    pub top_p: f64,
    #[serde(rename = "top_k")]
    pub top_k: u32,
    #[serde(rename = "repetition_penalty")]
    pub repetition_penalty: f64,
    #[serde(rename = "frequency_penalty")]
    pub frequency_penalty: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_model_profile_serialization() {
        let profile = ModelProfile {
            display_name: "Test".to_string(),
            image: "test/image".to_string(),
            served_name: "test-serve".to_string(),
            gpu_util: 0.9,
            tensor_parallel: 2,
            sampler_config: SamplerConfig {
                temperature: 0.5,
                top_p: 0.9,
                top_k: 10,
                repetition_penalty: 1.0,
                frequency_penalty: 0.0,
            },
            extra_args: "--flag".to_string(),
            docker_image: None,
            env: HashMap::new(),
        };

        let json = profile.sampler_to_json();
        assert!(json.contains("temperature"));
        assert!(json.contains("0.5"));
    }

    #[test]
    fn test_sampler_config_roundtrip() {
        let orig = SamplerConfig {
            temperature: 0.7,
            top_p: 0.95,
            top_k: 50,
            repetition_penalty: 1.1,
            frequency_penalty: 0.3,
        };

        let json = serde_json::to_string(&orig).expect("serialize");
        let roundtrip: SamplerConfig = serde_json::from_str(&json).expect("deserialize");

        assert_eq!(roundtrip.temperature, orig.temperature);
        assert_eq!(roundtrip.top_p, orig.top_p);
    }

    #[test]
    fn test_model_profile_clone_is_independent() {
        let orig = ModelProfile {
            display_name: "Original".to_string(),
            image: "img".to_string(),
            served_name: "serve".to_string(),
            gpu_util: 0.8,
            tensor_parallel: 4,
            sampler_config: SamplerConfig {
                temperature: 1.0,
                top_p: 0.9,
                top_k: 20,
                repetition_penalty: 1.0,
                frequency_penalty: 0.0,
            },
            extra_args: "".to_string(),
            docker_image: None,
            env: HashMap::new(),
        };

        let cloned = orig.clone();
        assert_eq!(orig.display_name, cloned.display_name);
    }
}
