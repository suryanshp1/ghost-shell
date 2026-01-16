#!/bin/bash
# One-command setup script for ghost-shell

echo "🔧 Setting up ghost-shell shell integration..."

# Ensure PATH includes ~/.local/bin
if [[ ":$PATH:" != *":$HOME/.local/bin:"* ]]; then
    echo "export PATH=\"\$HOME/.local/bin:\$PATH\"" >> ~/.bashrc
    echo "✓ Added ~/.local/bin to PATH in ~/.bashrc"
fi

# Install hooks
mkdir -p ~/.config/ghost
cp hooks/ghost.bash ~/.config/ghost/ 2>/dev/null || echo "✓ Bash hook already installed"
cp hooks/ghost.zsh ~/.config/ghost/ 2>/dev/null || echo "✓ Zsh hook already installed"

# Add to bashrc if not already there
if ! grep -q "ghost-shell" ~/.bashrc 2>/dev/null; then
    cat >> ~/.bashrc << 'EOFBASH'

# Ghost-shell integration
[ -f "$HOME/.config/ghost/ghost.bash" ] && source "$HOME/.config/ghost/ghost.bash"
EOFBASH
    echo "✓ Added ghost-shell to ~/.bashrc"
else
    echo "✓ Ghost-shell already in ~/.bashrc"
fi

# Add to zshrc if it exists and not already configured
if [ -f ~/.zshrc ] && ! grep -q "ghost-shell" ~/.zshrc 2>/dev/null; then
    cat >> ~/.zshrc << 'EOFZSH'

# Ghost-shell integration
[ -f "$HOME/.config/ghost/ghost.zsh" ] && source "$HOME/.config/ghost/ghost.zsh"
EOFZSH
    echo "✓ Added ghost-shell to ~/.zshrc"
fi

echo ""
echo "========================================="
echo "  Setup Complete!"
echo "========================================="
echo ""
echo "Next step: Restart your shell"
echo ""
echo "  exec \$SHELL"
echo ""
echo "Or source manually:"
echo "  source ~/.bashrc"
echo ""
