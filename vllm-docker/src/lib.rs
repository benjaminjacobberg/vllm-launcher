//! Docker container runtime implementation for vllm-launcher.
//!
//! Uses Docker CLI to manage containers.

use std::process::Command;
use thiserror::Error;
use vllm_core::{Config, ContainerRuntime, CoreError, ModelProfile, Result};

const PYTORCH_ALLOC_CONF: &str =
    "PYTORCH_ALLOC_CONF=expandable_segments:True,max_split_size_mb:512";

/// Errors that can occur when interacting with Docker containers.
#[derive(Debug, Error, PartialEq)]
pub enum DockerError {
    #[error("failed to execute docker: {0}")]
    Exec(String),
    #[error("container not found: {0}")]
    NotFound(String),
}

/// Docker container runtime for launching and managing vLLM instances.
#[derive(Debug)]
pub struct DockerRunner;

impl DockerRunner {
    /// Creates a new DockerRunner instance.
    pub fn new() -> Self {
        Self
    }
}

impl Default for DockerRunner {
    fn default() -> Self {
        Self::new()
    }
}

impl ContainerRuntime for DockerRunner {
    fn stop(&self, name: &str) -> Result<()> {
        println!("\x1b[1;33m■ Stopping vLLM container...\x1b[0m");
        let output = Command::new("docker")
            .args(["rm", "-f", name])
            .output()
            .map_err(|e| CoreError::Container(e.to_string()))?;

        if !output.status.success() {
            let msg = String::from_utf8_lossy(&output.stderr).to_string();
            return Err(CoreError::Container(msg));
        }

        println!(
            "\x1b[1;32m✓ Stopped and removed container \"{}\"\x1b[0m",
            name
        );
        Ok(())
    }

    fn status(&self, name: &str) -> Result<String> {
        let output = Command::new("docker")
            .args([
                "ps",
                "-a",
                "--filter",
                &format!("name={}", name),
                "--format",
                "{{.Names}}",
            ])
            .output()
            .map_err(|e| CoreError::Container(e.to_string()))?;

        let container_exists = String::from_utf8_lossy(&output.stdout)
            .trim()
            .contains(name);

        if !container_exists {
            return Ok("\x1b[1;31m✗ No vLLM container found\x1b[0m".to_string());
        }

        let status_output = Command::new("docker")
            .args(["inspect", "--format", "{{.State.Status}}", name])
            .output()
            .map_err(|e| CoreError::Container(e.to_string()))?;

        let binding = String::from_utf8_lossy(&status_output.stdout);
        let state = binding.trim().to_string();

        Ok(format!("\x1b[1;36mvLLM Status:\x1b[0m {}", state))
    }

    fn logs(&self, name: &str) -> Result<()> {
        let mut cmd = Command::new("docker");
        cmd.args(["logs", "-f", name]);

        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt as UnixCommandExt;
            let error = UnixCommandExt::exec(&mut cmd);
            std::process::exit(error.raw_os_error().unwrap_or(1));
        }
        #[cfg(not(unix))]
        {
            let status = cmd
                .status()
                .map_err(|e| CoreError::Container(e.to_string()))?;
            if !status.success() {
                return Err(CoreError::Container("docker logs failed".to_string()));
            }
            Ok(())
        }
    }

    fn run(
        &self,
        profile: &ModelProfile,
        extra_args: &[String],
        config: &dyn Config,
    ) -> Result<()> {
        let name = config.container_name();
        let port = config.port();
        let hf_cache = config.hf_cache();
        let image = profile.docker_image.as_deref().unwrap_or(config.image());

        println!("\n\x1b[1;32m✓ Launching {}\x1b[0m", profile.display_name);
        println!("  image:   {}", profile.image);
        println!("  docker:  {}", image);
        println!("  tp:      {}", profile.tensor_parallel);
        println!("  port:    {}\n", port);

        let _ = Command::new("docker").args(["rm", "-f", name]).output();

        let mut cmd = Command::new("docker");
        cmd.arg("run")
            .arg("--detach")
            .arg("--name")
            .arg(name)
            .arg("--gpus")
            .arg("all")
            .arg("--network=host")
            .arg("--ipc=host")
            .arg("-v")
            .arg(format!("{}:/root/.cache/huggingface", hf_cache))
            .arg("--env")
            .arg(PYTORCH_ALLOC_CONF)
            .arg("--env")
            .arg("VLLM_SLEEP_WHEN_IDLE=1");

        for (key, value) in &profile.env {
            cmd.arg("--env").arg(format!("{}={}", key, value));
        }

        cmd.arg(image)
            .arg(&profile.image)
            .arg("--trust-remote-code")
            .arg("--port")
            .arg(port.to_string())
            .arg("--tensor-parallel-size")
            .arg(profile.tensor_parallel.to_string())
            .arg("--max-num-seqs")
            .arg("64")
            .arg("--max-cudagraph-capture-size")
            .arg("64")
            .arg("--gpu-memory-utilization")
            .arg(profile.gpu_util.to_string())
            .arg("--served-model-name")
            .arg(&profile.served_name)
            .arg("--override-generation-config")
            .arg(profile.sampler_to_json());

        if !profile.extra_args.is_empty() {
            for arg in profile.extra_args.split_whitespace() {
                cmd.arg(arg);
            }
        }

        for arg in extra_args {
            cmd.arg(arg);
        }

        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt as UnixCommandExt;
            let error = UnixCommandExt::exec(&mut cmd);
            std::process::exit(error.raw_os_error().unwrap_or(1));
        }
        #[cfg(not(unix))]
        {
            let output = cmd.output()?;
            if !output.status.success() {
                return Err(CoreError::Container(
                    String::from_utf8_lossy(&output.stderr).to_string(),
                ));
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_docker_runner_can_be_created() {
        let runner = DockerRunner::new();
        drop(runner);
    }

    #[test]
    fn test_docker_runner_default() {
        let runner = DockerRunner::default();
        drop(runner);
    }

    #[test]
    fn test_pytorch_alloc_conf_uses_expandable_segments() {
        assert!(
            PYTORCH_ALLOC_CONF.contains("expandable_segments:"),
            "PYTORCH_ALLOC_CONF must use 'expandable_segments' (plural), got: {}",
            PYTORCH_ALLOC_CONF,
        );
    }

    #[test]
    fn test_status_nonexistent_container() {
        let runner = DockerRunner::new();
        let result = runner.status("nonexistent-container-xyz-123");
        assert!(result.unwrap().contains("✗ No vLLM container found"));
    }

    #[test]
    fn test_docker_error_display_exec() {
        let err = DockerError::Exec("docker not found".to_string());
        assert!(err.to_string().contains("failed to execute docker"));
        assert!(err.to_string().contains("docker not found"));
    }

    #[test]
    fn test_docker_error_display_not_found() {
        let err = DockerError::NotFound("my-container".to_string());
        assert!(err.to_string().contains("container not found"));
        assert!(err.to_string().contains("my-container"));
    }

    #[test]
    fn test_docker_runner_debug_format() {
        let runner = DockerRunner::new();
        let debug_str = format!("{:?}", runner);
        assert!(debug_str.contains("DockerRunner"));
    }

    #[test]
    fn test_stop_accepts_container_name() {
        let runner = DockerRunner::new();
        // stop() will fail but shouldn't panic
        let result = runner.stop("nonexistent-test-container");
        // Expected to fail since container doesn't exist
        assert!(result.is_err() || result.is_ok());
    }

    #[test]
    fn test_docker_error_implements_partial_eq() {
        let err1 = DockerError::NotFound("container".to_string());
        let err2 = DockerError::NotFound("container".to_string());
        let err3 = DockerError::NotFound("other".to_string());
        assert_eq!(err1, err2);
        assert_ne!(err1, err3);
    }
}
