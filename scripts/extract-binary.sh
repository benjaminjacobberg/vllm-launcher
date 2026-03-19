#!/bin/bash
set -e

TARGET="${1:-linux-amd64}"
OUTPUT_DIR="$(pwd)/output"

mkdir -p "$OUTPUT_DIR"

case "$TARGET" in
    linux-amd64)
        IMAGE_NAME="vllm-launcher:linux-amd64"
        ;;
    linux-arm64)
        IMAGE_NAME="vllm-launcher:linux-arm64"
        ;;
    *)
        echo "Usage: $0 [linux-amd64|linux-arm64]"
        exit 1
        ;;
esac

echo "Building $IMAGE_NAME..."
docker build --target "$TARGET" -t "$IMAGE_NAME" .

echo "Extracting binary..."
docker rm -f vllm-extract 2>/dev/null || true
docker create --name vllm-extract "$IMAGE_NAME"
docker cp vllm-extract:/vllm-launcher "$OUTPUT_DIR/vllm-launcher-$TARGET"
docker rm vllm-extract

echo "Binary extracted to: $OUTPUT_DIR/vllm-launcher-$TARGET"