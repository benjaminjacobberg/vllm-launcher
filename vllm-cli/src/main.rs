//! Command-line interface for vllm-launcher.
//!
//! Entry point for starting, stopping, and managing vLLM containers.

mod help;

use vllm_config::AppSettings;
use vllm_core::{Config, ContainerRuntime, ModelBackend, Selector};
use vllm_docker::DockerRunner;
use vllm_model::YamlRepository;
use vllm_ui::TuiSelector;

/// Parse command-line arguments into Command enum.
/// Used by both main() and tests.
fn parse_args_to_command(args: &[String]) -> Command {
    if args.len() > 1 {
        let first_arg = args[1].trim_start_matches('-');
        match first_arg {
            "stop" => Command::Stop,
            "status" | "stat" => Command::Status,
            "logs" | "log" => Command::Logs,
            "help" | "h" => Command::Help,
            _ => Command::Start,
        }
    } else {
        Command::Start
    }
}

enum Command {
    Start,
    Stop,
    Status,
    Logs,
    Help,
}

/// Entrypoint for the vllm-launcher CLI.
///
/// Parses command-line arguments and dispatches to the appropriate
/// container runtime action (start, stop, status, logs).
fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let cmd = parse_args_to_command(&args);

    if matches!(cmd, Command::Help) {
        help::print_help();
        return Ok(());
    }

    let config = AppSettings::default();
    let model_backend = YamlRepository::from_file("model.yaml")?;
    let runtime: Box<dyn ContainerRuntime> = Box::new(DockerRunner::new());
    let selector = TuiSelector::new();

    match cmd {
        Command::Stop => {
            runtime.stop(config.container_name())?;
        }
        Command::Status => {
            let status = runtime.status(config.container_name())?;
            println!("{}", status);
        }
        Command::Logs => {
            runtime.logs(config.container_name())?;
        }
        Command::Start => {
            let profiles = model_backend.get_all();
            if profiles.is_empty() {
                anyhow::bail!("No model profile found in model.yaml");
            }

            if let Some(selected_idx) = selector.select(&profiles) {
                let profile = model_backend.get_by_index(selected_idx).unwrap();
                let extra_args: Vec<String> = if args.len() > 2 {
                    args[2..].to_vec()
                } else {
                    vec![]
                };
                runtime.run(profile, &extra_args, &config)?;
            }
        }
        Command::Help => unreachable!(),
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_command_enum_exists() {
        use super::Command;
        let _cmd_stop = Command::Stop;
        let _cmd_status = Command::Status;
        let _cmd_start = Command::Start;
        let _cmd_logs = Command::Logs;
    }

    #[test]
    fn test_cli_parsing_logic() {
        let args_stop = vec!["prog".to_string(), "--stop".to_string()];
        let cmd = super::parse_args_to_command(&args_stop);
        assert!(matches!(cmd, super::Command::Stop));

        let args_status = vec!["prog".to_string(), "status".to_string()];
        let cmd = super::parse_args_to_command(&args_status);
        assert!(matches!(cmd, super::Command::Status));

        let args_logs = vec!["prog".to_string(), "logs".to_string()];
        let cmd = super::parse_args_to_command(&args_logs);
        assert!(matches!(cmd, super::Command::Logs));

        let args_log = vec!["prog".to_string(), "log".to_string()];
        let cmd = super::parse_args_to_command(&args_log);
        assert!(matches!(cmd, super::Command::Logs));

        let args_bare = vec!["prog".to_string()];
        let cmd = super::parse_args_to_command(&args_bare);
        assert!(matches!(cmd, super::Command::Start));
    }

    #[test]
    fn test_cli_parsing_help() {
        for arg in &["help", "--help", "-h"] {
            let args = vec!["prog".to_string(), arg.to_string()];
            let cmd = super::parse_args_to_command(&args);
            assert!(
                matches!(cmd, super::Command::Help),
                "failed for arg: {}",
                arg
            );
        }
    }
}
