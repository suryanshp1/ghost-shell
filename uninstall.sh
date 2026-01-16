#!/usr/bin/env bash
# Ghost-Shell Uninstallation Script

set -e

echo "========================================="
echo "  Ghost-Shell Uninstallation"
echo "========================================="
echo ""

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Stop daemon if running
echo "Stopping daemon..."
if command -v ghost >/dev/null 2>&1; then
    ghost off 2>/dev/null || true
fi

# Remove binaries
echo "Removing binaries..."
rm -f "$HOME/.local/bin/ghost"
rm -f "$HOME/.local/bin/ghostd"
echo -e "${GREEN}✓${NC} Binaries removed"

# Remove shell hooks from rc files
echo "Removing shell integration..."

for rc_file in "$HOME/.bashrc" "$HOME/.zshrc" "$HOME/.config/fish/config.fish"; do
    if [ -f "$rc_file" ]; then
        # Create backup
        cp "$rc_file" "$rc_file.ghost-backup"
        
        # Remove ghost-shell lines
        grep -v "ghost-shell" "$rc_file" > "$rc_file.tmp" || true
        mv "$rc_file.tmp" "$rc_file"
        
        echo -e "${GREEN}✓${NC} Cleaned $rc_file"
    fi
done

# Ask about data removal
echo ""
echo -e "${YELLOW}Data directories:${NC}"
echo "  ~/.local/share/ghost (command history)"
echo "  ~/.config/ghost (configuration and hooks)"
echo ""
read -p "Remove all ghost-shell data? This CANNOT be undone [y/N]: " -n 1 -r
echo

if [[ $REPLY =~ ^[Yy]$ ]]; then
    rm -rf "$HOME/.local/share/ghost"
    rm -rf "$HOME/.config/ghost"
    echo -e "${GREEN}✓${NC} All data removed"
else
    echo -e "${YELLOW}⚠${NC} Data preserved. You can manually delete:"
    echo "  rm -rf ~/.local/share/ghost"
    echo "  rm -rf ~/.config/ghost"
fi

echo ""
echo "========================================="
echo -e "${GREEN}  Uninstallation Complete${NC}"
echo "========================================="
echo ""
echo "Ghost-shell has been removed."
echo "Please restart your shell for changes to take effect."
echo ""
