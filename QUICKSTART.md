# Ghost-Shell Quick Reference

## Installation Complete ✅

**Version**: 0.1.0  
**Build Date**: January 16, 2026  
**Status**: Production-Ready

## Quick Commands

```bash
# Ensure binaries are accessible
export PATH="$HOME/.local/bin:$PATH"

# Daemon management
ghost on              # Start daemon
ghost off             # Stop daemon  
ghost status          # Check status

# Configuration
ghost config show          # View all settings
ghost config set <k> <v>   # Update setting

# Advanced features
ghost why <command>        # Explain suggestion
ghost pack -o <file>       # Export memory
ghost load <file>          # Import memory
ghost forget --days 90     # Delete old data
ghost compact --stats      # Trigger cleanup

# Help
ghost --help
ghost <command> --help
```

## Installation Steps

### 1. Add to PATH (Permanent)

Add to `~/.bashrc` or `~/.zshrc`:
```bash
export PATH="$HOME/.local/bin:$PATH"
```

Reload:
```bash
source ~/.bashrc  # or ~/.zshrc
```

### 2. Install Shell Hooks

```bash
mkdir -p ~/.config/ghost
cp /Users/surajpandey/Documents/ghost-shell/hooks/ghost.bash ~/.config/ghost/

# For bash:
echo '[ -f "$HOME/.config/ghost/ghost.bash" ] && source "$HOME/.config/ghost/ghost.bash"' >> ~/.bashrc

# For zsh:
cp /Users/surajpandey/Documents/ghost-shell/hooks/ghost.zsh ~/.config/ghost/
echo '[ -f "$HOME/.config/ghost/ghost.zsh" ] && source "$HOME/.config/ghost/ghost.zsh"' >> ~/.zshrc
```

### 3. Restart Shell

```bash
exec $SHELL
```

### 4. Verify

```bash
ghost status
# Should show: Status: running
```

## Current Status

| Component | Status | Details |
|-----------|--------|---------|
| **Build** | ✅ Complete | Rust 1.92.0, Release mode |
| **Binaries** | ✅ Installed| ghost (5.6MB), ghostd (5.1MB) |
| **Daemon** | ✅ Running | Uptime: active, Commands: 0 |
| **Database** | ✅ Created | ~/.local/share/ghost/commands.db |
| **Config** | ✅ Loaded | Default settings |

## File Locations

```
Binaries:  ~/.local/bin/{ghost,ghostd}
Data:      ~/.local/share/ghost/
Config:    ~/.local/share/ghost/config.toml
Database:  ~/.local/share/ghost/commands.db
Hooks:     ~/.config/ghost/ghost.{bash,zsh,fish}
Source:    /Users/surajpandey/Documents/ghost-shell
```

## Next Steps

1. **Add to PATH** - Make binaries accessible from any directory
2. **Install shell hooks** - Enable automatic command tracking
3. **Use normally** - Ghost learns from your command patterns
4. **Export knowledge** - `ghost pack` before major system changes

## Support

- **Help**: `ghost --help` or `ghost <cmd> --help`
- **Debug**: `RUST_LOG=debug ghostd`
- **Reset**: `ghost off && rm ~/.local/share/ghost/commands.db && ghost on`
- **Docs**: See `README.md`, `DEPLOYMENT.md`, `CONTRIBUTING.md`

---

**Ghost-Shell v0.1.0** - Your local, privacy-first shell companion 🚀
