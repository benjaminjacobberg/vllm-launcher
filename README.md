# vllm-launcher

> **⚠️ Personal Project** — This was created for my own personal use. It may require significant customization to work in other environments.

CLI tool for managing vLLM containers with TUI model selection and YAML config.

## Building

### From Source

```bash
# Build the binary
cargo build --release
```

### Using Docker

Build a Linux amd64 binary using the provided Dockerfile:

```bash
docker build --target linux-amd64 -t vllm-launcher:linux-amd64 .
```

## Quick Start

```bash
# Run the app (launches TUI for model selection)
cargo run

# Run with specific command
cargo run -- start
cargo run -- stop
cargo run -- status
cargo run -- logs
cargo run -- help
```

The default vLLM runtime image is `vllm/vllm-openai:cu130-nightly-x86_64`, which matches
CUDA 13 on x86_64 hosts such as RTX PRO 6000 Blackwell systems. Override it in your config
if you want to pin a different tag.

## Run Tests

```bash
cargo test
```

## Architecture

```mermaid
%%{init: {'theme': 'base'}}%%
flowchart TD
    subgraph Internal_Crates["Workspace Crates"]
        CLI["vllm-cli<br/>Entry Point"]
        CORE["vllm-core<br/>Core Trait Abstractions"]
        CONFIG["vllm-config<br/>Settings/Types"]
        MODEL["vllm-model<br/>YAML Repository"]
        DOCKER["vllm-docker<br/>Docker Runtime"]
        UI["vllm-ui<br/>Terminal UI"]
    end

    %% Direct dependencies (arrow points FROM -> TO)
    CLI     --> CONFIG
    CLI     --> MODEL
    CLI     --> DOCKER
    CLI     --> UI
    
    CONFIG --> CORE
    MODEL  --> CORE
    DOCKER --> CORE
    DOCKER --> CONFIG
    UI     --> CORE
    
    style CLI fill:#f96,stroke:#333,stroke-width:2px
    style CORE fill:#9f6,stroke:#333,stroke-width:2px
    style CONFIG fill:#69f,stroke:#333,stroke-width:2px
    style MODEL fill:#f69,stroke:#333,stroke-width:2px
    style DOCKER fill:#96f,stroke:#333,stroke-width:2px
    style UI fill:#ff9,stroke:#333,stroke-width:2px
```

## Command Flows

### Interactive Mode (TUI)

Launches the TUI for model selection when no command argument is provided.

```mermaid
sequenceDiagram
    participant U as User
    participant CLI as vllm-cli
    participant CLAP as clap
    participant MDL as vllm-model
    participant UI as vllm-ui
    participant DKR as vllm-docker

    U->>CLI: cargo run
    CLI->>CLAP: parse_args()
    CLAP-->>CLI: NoCommand
    CLI->>MDL: load_model()
    MDL-->>CLI: model profiles
    CLI->>UI: launch_tui(profiles)
    UI->>U: display model picker
    U->>UI: select model
    UI-->>CLI: selected_profile
    CLI->>DKR: start_container(selected_profile)
    DKR-->>CLI: Result
    CLI->>U: show success/error
```

### Start Command

Starts a vLLM container with the specified model.

```mermaid
sequenceDiagram
    participant U as User
    participant CLI as vllm-cli
    participant CLAP as clap
    participant CFG as vllm-config
    participant MDL as vllm-model
    participant DKR as vllm-docker

    U->>CLI: cargo run -- start
    CLI->>CLAP: parse_args()
    CLAP-->>CLI: Command::Start
    CLI->>CFG: load_config()
    CFG-->>CLI: AppConfig
    CLI->>MDL: load_models()
    MDL-->>CLI: model profiles
    CLI->>DKR: ensure_image_pulled(image)
    DKR-->>CLI: Ok
    CLI->>DKR: create_container(config, profile)
    DKR-->>CLI: ContainerStarted
    CLI->>U: "✓ Container started"
```

### Stop Command

Stops all running vLLM containers.

```mermaid
sequenceDiagram
    participant U as User
    participant CLI as vllm-cli
    participant CLAP as clap
    participant DKR as vllm-docker

    U->>CLI: cargo run -- stop
    CLI->>CLAP: parse_args()
    CLAP-->>CLI: Command::Stop
    CLI->>DKR: list_containers()
    DKR-->>CLI: containers
    loop for each container
        CLI->>DKR: stop_container(id)
        DKR-->>CLI: Ok
    end
    CLI->>U: "✓ Containers stopped"
```

### Status Command

Shows the status of all vLLM containers.

```mermaid
sequenceDiagram
    participant U as User
    participant CLI as vllm-cli
    participant CLAP as clap
    participant DKR as vllm-docker

    U->>CLI: cargo run -- status
    CLI->>CLAP: parse_args()
    CLAP-->>CLI: Command::Status
    CLI->>DKR: list_containers()
    DKR-->>CLI: containers
    CLI->>DKR: inspect_containers()
    DKR-->>CLI: container details
    CLI->>U: print status table
```

### Logs Command

Streams logs from the vLLM container.

```mermaid
sequenceDiagram
    participant U as User
    participant CLI as vllm-cli
    participant CLAP as clap
    participant DKR as vllm-docker

    U->>CLI: cargo run -- logs [--tail N]
    CLI->>CLAP: parse_args()
    CLAP-->>CLI: Logs command
    CLI->>DKR: get_container_logs(tail)
    DKR-->>CLI: LogStream
    CLI->>U: stream to stdout
```

### Help Command

Shows usage information.

```mermaid
sequenceDiagram
    participant U as User
    participant CLI as vllm-cli
    participant CLAP as clap

    U->>CLI: cargo run -- help
    CLI->>CLAP: parse args
    CLAP-->>CLI: Command::Help
    CLI->>U: print help text
```

## Project Structure

| Path | Description |
|------|-------------|
| `vllm-cli/` | CLI entry point |
| `vllm-core/` | Core trait abstractions |
| `vllm-config/` | App settings/type definition |
| `vllm-model/` | YAML model repository |
| `vllm-docker/` | Docker runtime |
| `vllm-ui/` | Terminal UI |

### Dependency Graph

```
vllm-cli    → vllm-core, vllm-config, vllm-model, vllm-docker, vllm-ui
vllm-config → vllm-core
vllm-model  → vllm-core
vllm-docker → vllm-core, vllm-config
vllm-ui     → vllm-core
vllm-core   → (base - no internal dependency)
```

## Configuration

Edit `model.yaml` to add/configure models.
