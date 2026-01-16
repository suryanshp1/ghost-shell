#!/usr/bin/env bash
# Build script for ghost-shell release binaries

set -e

echo "========================================="
echo "  Ghost-Shell Release Build"
echo "========================================="
echo ""

# Check for Rust
if ! command -v cargo >/dev/null 2>&1; then
    echo "Error: Rust/Cargo not found. Install from https://rustup.rs"
    exit 1
fi

# Build in release mode with optimizations
echo "Building release binaries..."
echo "This may take a few minutes..."
echo ""

RUSTFLAGS="-C target-cpu=native" cargo build --release

echo ""
echo "✓ Build complete"
echo ""

# Show binary sizes
echo "Binary sizes:"
ls -lh target/release/ghost target/release/ghostd | awk '{print "  " $9 ": " $5}'

echo ""

# Strip binaries to reduce size
if command -v strip >/dev/null 2>&1; then
    echo "Stripping debug symbols..."
    strip target/release/ghost
    strip target/release/ghostd
    echo "✓ Binaries stripped"
    echo ""
    echo "Final sizes:"
    ls -lh target/release/ghost target/release/ghostd | awk '{print "  " $9 ": " $5}'
    echo ""
fi

# Run tests
echo "Running tests..."
cargo test --release --workspace

echo ""
echo "========================================="
echo "  Build Successful"
echo "========================================="
echo ""
echo "Binaries are in: target/release/"
echo ""
echo "To install:"
echo "  cp target/release/{ghost,ghostd} ~/.local/bin/"
echo "  ./install.sh"
echo ""
