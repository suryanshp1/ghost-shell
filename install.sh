#!/usr/bin/env bash
# Ghost-Shell Installation Script
# Usage: curl -sSL https://ghost.sh/install.sh | sh

set -e

echo "========================================="
echo "  Ghost-Shell Installation"
echo "========================================="
echo ""

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Detect OS and architecture
OS="$(uname -s)"
ARCH="$(uname -m)"

echo "Detected OS: $OS"
echo "Detected Architecture: $ARCH"
echo ""

# Determine platform
case "$OS" in
    Linux*)     PLATFORM="linux";;
    Darwin*)    PLATFORM="macos";;
    MINGW*|MSYS*|CYGWIN*)
        echo -e "${YELLOW}Windows detected. Please use WSL (Windows Subsystem for Linux)${NC}"
        exit 1
        ;;
    *)
        echo -e "${RED}Unsupported OS: $OS${NC}"
        exit 1
        ;;
esac

case "$ARCH" in
    x86_64|amd64)   ARCH="x86_64";;
    arm64|aarch64)  ARCH="aarch64";;
    *)
        echo -e "${RED}Unsupported architecture: $ARCH${NC}"
        exit 1
        ;;
esac

# Installation directories
INSTALL_DIR="$HOME/.local/bin"
DATA_DIR="$HOME/.local/share/ghost"
CONFIG_DIR="$HOME/.config/ghost"

# Create directories
mkdir -p "$INSTALL_DIR"
mkdir -p "$DATA_DIR"
mkdir -p "$CONFIG_DIR"

echo "Installing to: $INSTALL_DIR"
echo ""

# Check if Rust/Cargo is available for building from source
BUILD_FROM_SOURCE=false
if command -v cargo >/dev/null 2>&1; then
    echo -e "${GREEN}✓${NC} Cargo detected"
    read -p "Build from source? (faster startup, optimized for your CPU) [y/N]: " -n 1 -r
    echo
    if [[ $REPLY =~ ^[Yy]$ ]]; then
        BUILD_FROM_SOURCE=true
    fi
fi

if [ "$BUILD_FROM_SOURCE" = true ]; then
    echo "Building ghost-shell from source..."
    
    # Clone or download source
    TEMP_DIR=$(mktemp -d)
    cd "$TEMP_DIR"
    
    echo "Downloading source code..."
    # In production, this would download from GitHub releases
    # For now, we'll assume source is already available
    
    if [ -d "$HOME/Documents/ghost-shell" ]; then
        echo "Using local source at ~/Documents/ghost-shell"
        cd "$HOME/Documents/ghost-shell"
    else
        echo -e "${RED}Source code not found. Please download or clone the repository first.${NC}"
        exit 1
    fi
    
    echo "Compiling with optimizations..."
    cargo build --release
    
    # Install binaries
    cp target/release/ghost "$INSTALL_DIR/"
    cp target/release/ghostd "$INSTALL_DIR/"
    
    echo -e "${GREEN}✓${NC} Built and installed binaries"
else
    echo "Downloading pre-built binaries..."
    echo -e "${YELLOW}⚠${NC} Pre-built binaries not yet available. Please build from source."
    echo ""
    echo "To build from source:"
    echo "  1. Install Rust: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    echo "  2. Clone repository: git clone https://github.com/ghost-shell/ghost-shell.git"
    echo "  3. Build: cd ghost-shell && cargo build --release"
    echo "  4. Install: cp target/release/{ghost,ghostd} ~/.local/bin/"
    exit 1
fi

# Install shell hooks
echo ""
echo "Installing shell integration hooks..."
cp hooks/ghost.bash "$CONFIG_DIR/"
cp hooks/ghost.zsh "$CONFIG_DIR/"
cp hooks/ghost.fish "$CONFIG_DIR/"
echo -e "${GREEN}✓${NC} Shell hooks installed"

# Detect user's shell
USER_SHELL=$(basename "$SHELL")
echo ""
echo "Detected shell: $USER_SHELL"

# Add to shell rc file
case "$USER_SHELL" in
    bash)
        RC_FILE="$HOME/.bashrc"
        HOOK_FILE="$CONFIG_DIR/ghost.bash"
        ;;
    zsh)
        RC_FILE="$HOME/.zshrc"
        HOOK_FILE="$CONFIG_DIR/ghost.zsh"
        ;;
    fish)
        RC_FILE="$HOME/.config/fish/config.fish"
        HOOK_FILE="$CONFIG_DIR/ghost.fish"
        mkdir -p "$HOME/.config/fish"
        ;;
    *)
        echo -e "${YELLOW}⚠${NC} Unsupported shell: $USER_SHELL"
        echo "Please manually add the appropriate hook from $CONFIG_DIR/"
        HOOK_FILE=""
        ;;
esac

if [ -n "$HOOK_FILE" ]; then
    # Check if already installed
    if grep -q "ghost-shell" "$RC_FILE" 2>/dev/null; then
        echo -e "${YELLOW}⚠${NC} Ghost-shell already configured in $RC_FILE"
    else
        echo "" >> "$RC_FILE"
        echo "# Ghost-shell integration" >> "$RC_FILE"
        echo "[ -f \"$HOOK_FILE\" ] && source \"$HOOK_FILE\"" >> "$RC_FILE"
        echo -e "${GREEN}✓${NC} Added ghost-shell to $RC_FILE"
    fi
fi

# Check if ~/.local/bin is in PATH
if [[ ":$PATH:" != *":$HOME/.local/bin:"* ]]; then
    echo ""
    echo -e "${YELLOW}⚠${NC} $HOME/.local/bin is not in your PATH"
    echo "Add this to your $RC_FILE:"
    echo "  export PATH=\"\$HOME/.local/bin:\$PATH\""
fi

# Create default config
CONFIG_FILE="$CONFIG_DIR/config.toml"
if [ ! -f "$CONFIG_FILE" ]; then
    cat > "$CONFIG_FILE" << 'EOF'
max_disk_mb = 500
accept_key = "tab"
local_confidence_threshold = 0.6
remote_llm_enabled = false
remote_endpoint = ""
telemetry_enabled = false
EOF
    echo -e "${GREEN}✓${NC} Created default configuration"
fi

echo ""
echo "========================================="
echo -e "${GREEN}  Installation Complete!${NC}"
echo "========================================="
echo ""
echo "Next steps:"
echo "  1. Restart your shell or run: source $RC_FILE"
echo "  2. Start the daemon: ghost on"
echo "  3. Check status: ghost status"
echo ""
echo "The daemon will learn from your command patterns over time."
echo "Use 'ghost --help' for all available commands."
echo ""
echo "Documentation: https://github.com/ghost-shell/ghost-shell"
echo ""
