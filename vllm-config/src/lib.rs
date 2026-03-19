//! Configuration implementation for vllm-launcher.
//!
//! Provides default settings that can be overridden.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use vllm_core::Config;

/// Application configuration settings.
///
/// # Example
///
/// ```
/// use vllm_config::AppSettings;
///
/// let settings = AppSettings {
///     container_name: "my-vllm".to_string(),
///     image: "vllm/vllm-openai:cu130-nightly-x86_64".to_string(),
///     port: 8080,
///     hf_cache: "/cache/huggingface".to_string(),
/// };
///
/// assert_eq!(settings.port, 8080);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    #[serde(default = "default_container_name")]
    pub container_name: String,
    #[serde(default = "default_image")]
    pub image: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default = "default_hf_cache")]
    pub hf_cache: String,
}

fn default_container_name() -> String {
    "vllm".to_string()
}

fn default_image() -> String {
    "vllm/vllm-openai:cu130-nightly-x86_64".to_string()
}

fn default_port() -> u16 {
    8000
}

fn default_hf_cache() -> String {
    dirs::cache_dir()
        .unwrap_or_else(|| PathBuf::from(".cache"))
        .join("huggingface")
        .to_string_lossy()
        .to_string()
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            container_name: default_container_name(),
            image: default_image(),
            port: default_port(),
            hf_cache: default_hf_cache(),
        }
    }
}

impl Config for AppSettings {
    fn container_name(&self) -> &str {
        &self.container_name
    }

    fn image(&self) -> &str {
        &self.image
    }

    fn port(&self) -> u16 {
        self.port
    }

    fn hf_cache(&self) -> &str {
        &self.hf_cache
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let settings = AppSettings::default();
        assert_eq!(settings.container_name, "vllm");
        assert_eq!(settings.port, 8000);
    }

    #[test]
    fn test_app_settings_config_trait_methods() {
        let settings = AppSettings::default();

        assert_eq!(settings.container_name(), "vllm");
        assert_eq!(settings.image(), "vllm/vllm-openai:cu130-nightly-x86_64");
        assert_eq!(settings.port(), 8000);
        assert!(settings.hf_cache().contains("huggingface"));
    }

    #[test]
    fn test_custom_settings_config_trait() {
        let settings = AppSettings {
            container_name: "custom-container".to_string(),
            image: "custom/image:v1".to_string(),
            port: 9000,
            hf_cache: "/custom/cache".to_string(),
        };

        assert_eq!(settings.container_name(), "custom-container");
        assert_eq!(settings.image(), "custom/image:v1");
        assert_eq!(settings.port(), 9000);
        assert_eq!(settings.hf_cache(), "/custom/cache");
    }

    #[test]
    fn test_app_settings_implements_config() {
        fn accept_config<C: vllm_core::Config>(config: C) {
            assert!(!config.container_name().is_empty());
            assert!(!config.image().is_empty());
        }

        let settings = AppSettings::default();
        accept_config(settings);
    }
}
