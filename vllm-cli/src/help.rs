//! CLI help and usage information.

/// Prints the help message with usage instructions.
pub fn print_help() {
    println!("vllm-launcher - Launch and manage vLLM model containers");
    println!();
    println!("USAGE:");
    println!("    vllm-launcher [COMMAND] [ARGS...]");
    println!();
    println!("COMMANDS:");
    println!("    start          Launch a model container (default)");
    println!("    stop           Stop and remove the running container");
    println!("    status, stat   Show container status");
    println!("    logs, log      Follow container logs (docker logs -f)");
    println!("    help, -h       Show this help message");
    println!();
    println!("EXAMPLES:");
    println!("    vllm-launcher              Start with interactive model selector");
    println!("    vllm-launcher start --arg  Pass extra arguments to the container");
    println!("    vllm-launcher stop         Stop the running container");
    println!("    vllm-launcher status       Check container status");
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_print_help_is_callable() {
        // Just verify the function is callable - output goes to stdout
        super::print_help();
    }

    #[test]
    fn test_print_help_runs_without_panic() {
        use std::panic;
        let result = panic::catch_unwind(|| {
            super::print_help();
        });
        assert!(result.is_ok());
    }
}
