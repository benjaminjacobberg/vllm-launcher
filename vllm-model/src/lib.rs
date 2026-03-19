//! Model repository implementation for vllm-launcher.
//!
//! Loads model profile from YAML files.

use std::fs;
use std::path::Path;
use vllm_core::{ModelBackend, ModelProfile};

/// Repository for loading model profiles from YAML files.
#[derive(Debug)]
pub struct YamlRepository {
    profiles: Vec<ModelProfile>,
}

impl YamlRepository {
    /// Load model profiles from a YAML file.
    ///
    /// # Example
    ///
    /// ```ignore
    /// use vllm_model::YamlRepository;
    ///
    /// let repo = YamlRepository::from_file("model.yaml")?;
    /// for profile in repo.get_all() {
    ///     println!("{}", profile.display_name);
    /// }
    /// ```
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, vllm_core::CoreError> {
        let content = fs::read_to_string(path)?;
        let data: ModelsYamlWrapper = serde_yaml::from_str(&content)?;
        Ok(Self {
            profiles: data.items,
        })
    }
}

impl ModelBackend for YamlRepository {
    fn get_all(&self) -> Vec<ModelProfile> {
        self.profiles.clone()
    }

    fn get_by_index(&self, index: usize) -> Option<&ModelProfile> {
        self.profiles.get(index)
    }
}

#[derive(Debug, serde::Deserialize)]
struct ModelsYamlWrapper {
    #[serde(rename = "model_profiles")]
    items: Vec<ModelProfile>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use vllm_core::SamplerConfig;

    #[test]
    fn test_models_profiles_plural_should_fail_like_in_production() {
        // Reproduction of production bug: model.yaml uses "models_profiles" (plural)
        // but the deserializer expects "model_profiles" (singular)
        let yaml = concat!(
            "models_profiles:\n",
            "  - display_name: Test\n",
            "    image: test/image\n",
            "    served_name: test\n",
            "    gpu_util: 0.9\n",
            "    tensor_parallel: 2\n",
            "    sampler_config:\n",
            "      temperature: 1.0\n",
            "      top_p: 0.95\n",
            "      top_k: 40\n",
            "      repetition_penalty: 1.1\n",
            "      frequency_penalty: 0.4\n",
            "    extra_args: --arg1"
        );

        let result: Result<ModelsYamlWrapper, _> = serde_yaml::from_str(yaml);
        assert!(
            result.is_err(),
            "Should fail with 'missing field `model_profiles`' when using plural form"
        );
    }

    #[test]
    fn test_yaml_parse() {
        let yaml = concat!(
            "model_profiles:\n",
            "  - display_name: Test\n",
            "    image: test/image\n",
            "    served_name: test\n",
            "    gpu_util: 0.9\n",
            "    tensor_parallel: 2\n",
            "    sampler_config:\n",
            "      temperature: 1.0\n",
            "      top_p: 0.95\n",
            "      top_k: 40\n",
            "      repetition_penalty: 1.1\n",
            "      frequency_penalty: 0.4\n",
            "    extra_args: --arg1"
        );

        let data: ModelsYamlWrapper = serde_yaml::from_str(yaml).expect("valid yaml");
        assert_eq!(data.items.len(), 1);
    }

    #[test]
    fn test_get_all_returns_cloned_profiles() {
        let repo = YamlRepository {
            profiles: vec![ModelProfile {
                display_name: "Test".to_string(),
                image: "test/image".to_string(),
                served_name: "test".to_string(),
                gpu_util: 0.9,
                tensor_parallel: 2,
                sampler_config: SamplerConfig {
                    temperature: 1.0,
                    top_p: 0.95,
                    top_k: 40,
                    repetition_penalty: 1.1,
                    frequency_penalty: 0.4,
                },
                extra_args: "".to_string(),
                docker_image: None,
                env: HashMap::new(),
            }],
        };

        let profiles = repo.get_all();
        assert_eq!(profiles.len(), 1);

        let modified = &profiles[0];
        let original = &repo.get_by_index(0).unwrap();

        assert_eq!(modified.display_name, original.display_name);
    }

    #[test]
    fn test_get_by_index_out_of_bound() {
        let repo = YamlRepository { profiles: vec![] };
        assert!(repo.get_by_index(0).is_none());
        assert!(repo.get_by_index(5).is_none());
    }

    #[test]
    fn test_yaml_repository_from_file_valid() {
        // Create temp file with valid YAML
        let dir = std::env::temp_dir();
        let file_path = dir.join("test_model.yaml");
        std::fs::write(
            &file_path,
            r#"model_profiles:
  - display_name: TestModel
    image: test/model:latest
    served_name: test
    gpu_util: 0.9
    tensor_parallel: 2
    extra_args: ""
    sampler_config:
      temperature: 0.8
      top_p: 0.95
      top_k: 50
      repetition_penalty: 1.1
      frequency_penalty: 0.3
"#,
        )
        .unwrap();

        let repo = YamlRepository::from_file(&file_path).unwrap();
        let profiles = repo.get_all();
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].display_name, "TestModel");

        std::fs::remove_file(file_path).ok();
    }

    #[test]
    fn test_yaml_repository_from_file_not_found() {
        let result = YamlRepository::from_file("/nonexistent/path/model.yaml");
        assert!(result.is_err());
    }

    #[test]
    fn test_yaml_repository_from_file_invalid_yaml() {
        let dir = std::env::temp_dir();
        let file_path = dir.join("invalid_model.yaml");
        std::fs::write(&file_path, "invalid: yaml: content:").unwrap();

        let result = YamlRepository::from_file(&file_path);
        assert!(result.is_err());

        std::fs::remove_file(file_path).ok();
    }

    #[test]
    fn test_yaml_repository_with_env_vars() {
        let dir = std::env::temp_dir();
        let file_path = dir.join("test_env_model.yaml");
        std::fs::write(
            &file_path,
            r#"model_profiles:
  - display_name: EnvModel
    image: env/model:latest
    served_name: env
    gpu_util: 0.95
    tensor_parallel: 4
    extra_args: ""
    sampler_config:
      temperature: 1.0
      top_p: 0.9
      top_k: 0
      repetition_penalty: 1.0
      frequency_penalty: 0.0
    env:
      MODEL_NAME: test-model
      MAX_TOKENS: "2048"
"#,
        )
        .unwrap();

        let repo = YamlRepository::from_file(&file_path).unwrap();
        let profiles = repo.get_all();
        assert_eq!(profiles.len(), 1);
        assert_eq!(
            profiles[0].env.get("MODEL_NAME"),
            Some(&"test-model".to_string())
        );

        std::fs::remove_file(file_path).ok();
    }

    #[test]
    fn test_yaml_repository_with_docker_image_override() {
        let dir = std::env::temp_dir();
        let file_path = dir.join("test_docker_override.yaml");
        std::fs::write(
            &file_path,
            r#"model_profiles:
  - display_name: OverrideModel
    image: base/model:latest
    docker_image: custom/vllm:latest
    served_name: override
    gpu_util: 0.9
    tensor_parallel: 2
    extra_args: ""
    sampler_config:
      temperature: 1.0
      top_p: 0.9
      top_k: 0
      repetition_penalty: 1.0
      frequency_penalty: 0.0
"#,
        )
        .unwrap();

        let repo = YamlRepository::from_file(&file_path).unwrap();
        let profiles = repo.get_all();
        assert_eq!(
            profiles[0].docker_image,
            Some("custom/vllm:latest".to_string())
        );

        std::fs::remove_file(file_path).ok();
    }
}
