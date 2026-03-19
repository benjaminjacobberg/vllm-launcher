# syntax=docker/dockerfile:1
# https://docs.docker.com/build/experimental/features-dockerfile/

# ============================================================
# STAGE 1: DEPS - Build dependencies
# ============================================================
FROM rust:1.85-bookworm AS deps

RUN apt-get update && apt-get install -y --no-install-recommends \
    gcc-x86-64-linux-gnu \
    g++-x86-64-linux-gnu \
    libc6-dev-amd64-cross \
    && rm -rf /var/lib/apt/lists/*

# Install cross-compilation targets
RUN rustup target add x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu

# ============================================================
# STAGE 2: BUILD LINUX AMD64
# ============================================================
FROM deps AS build-linux-amd64

WORKDIR /build

COPY Cargo.toml Cargo.lock ./
COPY vllm-core ./vllm-core
COPY vllm-config ./vllm-config
COPY vllm-model ./vllm-model
COPY vllm-docker ./vllm-docker
COPY vllm-ui ./vllm-ui
COPY vllm-cli ./vllm-cli

ENV CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=x86_64-linux-gnu-gcc

RUN cargo build --release --locked --target x86_64-unknown-linux-gnu -p vllm-cli

# ============================================================
# STAGE 3: BUILD LINUX ARM64
# ============================================================
FROM deps AS build-linux-arm64

WORKDIR /build

COPY Cargo.toml Cargo.lock ./
COPY vllm-core ./vllm-core
COPY vllm-config ./vllm-config
COPY vllm-model ./vllm-model
COPY vllm-docker ./vllm-docker
COPY vllm-ui ./vllm-ui
COPY vllm-cli ./vllm-cli

RUN cargo build --release --locked --target aarch64-unknown-linux-gnu -p vllm-cli

# ============================================================
# STAGE 4: RUNTIME LINUX AMD64
# ============================================================
FROM gcr.io/distroless/cc-debian12 AS linux-amd64

COPY --from=build-linux-amd64 /build/target/x86_64-unknown-linux-gnu/release/vllm-launcher /vllm-launcher

ENTRYPOINT ["/vllm-launcher"]

# ============================================================
# STAGE 5: RUNTIME LINUX ARM64
# ============================================================
FROM debian:bookworm-slim AS linux-arm64

COPY --from=build-linux-arm64 /build/target/aarch64-unknown-linux-gnu/release/vllm-launcher /vllm-launcher

ENTRYPOINT ["/vllm-launcher"]