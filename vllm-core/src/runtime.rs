//! Trait definitions for pluggable backends.

use crate::types::ModelProfile;
use std::fmt::Debug;

/// Configuration provider trait.
///
/// Implementors can load settings from files, env var, or defaults.
/// Allows swapping config source without changing consumer code.
///
/// # Example
///
/// ```
/// use vllm_core::runtime::Config;
///
/// #[derive(Debug)]
/// struct MyConfig {
///     name: String,
///     image: String,
///     port: u16,
///     cache: String,
/// }
///
/// impl Config for MyConfig {
///     fn container_name(&self) -> &str { &self.name }
///     fn image(&self) -> &str { &self.image }
///     fn port(&self) -> u16 { self.port }
///     fn hf_cache(&self) -> &str { &self.cache }
/// }
///
/// let cfg = MyConfig {
///     name: "my-container".to_string(),
///     image: "vllm:latest".to_string(),
///     port: 8000,
///     cache: "/tmp/cache".to_string(),
/// };
/// assert_eq!(cfg.port(), 8000);
/// ```
pub trait Config: Debug {
    fn container_name(&self) -> &str;
    fn image(&self) -> &str;
    fn port(&self) -> u16;
    fn hf_cache(&self) -> &str;
}

/// Model backend trait.
///
/// Implementors can load model profiles from YAML, database, API, etc.
/// Allows swapping model storage without changing consumer code.
pub trait ModelBackend: Debug {
    fn get_all(&self) -> Vec<ModelProfile>;
    fn get_by_index(&self, index: usize) -> Option<&ModelProfile>;
}

/// Container runtime trait.
///
/// Implementors can use Docker, Podman, or mocked for tests.
/// Allows swapping container runtime without changing consumer code.
pub trait ContainerRuntime: Debug {
    fn stop(&self, name: &str) -> crate::Result<()>;
    fn status(&self, name: &str) -> crate::Result<String>;
    fn run(
        &self,
        profile: &ModelProfile,
        extra_args: &[String],
        config: &dyn Config,
    ) -> crate::Result<()>;
    fn logs(&self, name: &str) -> crate::Result<()>;
}

/// Interactive model selector trait.
///
/// Implementors can be CLI menus, GUIs, TTY prompts, etc.
/// Allows swapping UI without changing consumer code.
pub trait Selector: Debug {
    fn select(&self, profiles: &[ModelProfile]) -> Option<usize>;
}
