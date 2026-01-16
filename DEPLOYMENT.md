# Ghost-Shell Deployment Guide

## Prerequisites

### 1. Install Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

Verify installation:
```bash
rustc --version
cargo --version
```

### 2. System Dependencies

**Ubuntu/Debian:**
```bash
sudo apt update
sudo apt install build-essential pkg-config libsqlite3-dev
```

**macOS:**
```bash
# Xcode Command Line Tools (if not installed)
xcode-select --install
```

**Fedora/RHEL:**
```bash
sudo dnf install gcc make sqlite-devel
```

---

## Building Ghost-Shell

### Quick Build

```bash
cd /Users/surajpandey/Documents/ghost-shell

# Development build (faster, larger binary)
cargo build

# Release build (optimized, smaller binary)
./scripts/build.sh
```

### Build Options

```bash
# Build with specific target CPU optimizations
RUSTFLAGS="-C target-cpu=native" cargo build --release

# Build for specific target
cargo build --release --target x86_64-unknown-linux-gnu

# Build without default features (minimal build)
cargo build --release --no-default-features
```

---

## Installation

### Option 1: Automated Installation

```bash
./scripts/build.sh
./install.sh
```

### Option 2: Manual Installation

```bash
# Build
cargo build --release

# Copy binaries
cp target/release/ghost ~/.local/bin/
cp target/release/ghostd ~/.local/bin/

# Ensure ~/.local/bin is in PATH
echo 'export PATH="$HOME/.local/bin:$PATH"' >> ~/.bashrc
source ~/.bashrc

# Set up shell integration
mkdir -p ~/.config/ghost
cp hooks/ghost.bash ~/.config/ghost/  # for bash
cp hooks/ghost.zsh ~/.config/ghost/   # for zsh
cp hooks/ghost.fish ~/.config/ghost/  # for fish

# Add to your shell rc file
# For bash (~/.bashrc):
echo '[ -f "$HOME/.config/ghost/ghost.bash" ] && source "$HOME/.config/ghost/ghost.bash"' >> ~/.bashrc

# For zsh (~/.zshrc):
echo '[ -f "$HOME/.config/ghost/ghost.zsh" ] && source "$HOME/.config/ghost/ghost.zsh"' >> ~/.zshrc

# For fish (~/.config/fish/config.fish):
echo '[ -f "$HOME/.config/ghost/ghost.fish" ] && source "$HOME/.config/ghost/ghost.fish"' >> ~/.config/fish/config.fish
```

---

## First Run

### 1. Start the Daemon

```bash
ghost on
```

Expected output:
```
Starting ghost daemon...
✓ Ghost daemon started successfully
```

### 2. Verify Status

```bash
ghost status
```

Expected output:
```
Ghost daemon status:
  Status: running
  Uptime: 5 seconds
  Commands stored: 0
  Database size: 0.00 MB
```

### 3. Test Integration

```bash
# Restart your shell
exec $SHELL

# Run some commands
ls -la
cd /tmp
pwd
git status  # if in a git repo

# Check if ghost is recording
ghost status
# Should show: Commands stored: 3+
```

---

## Configuration

### View Current Config

```bash
ghost config show
```

### Customize Settings

```bash
# Increase disk quota to 1GB
ghost config set max-disk-mb 1000

# Change accept key to Ctrl-G (if Tab conflicts)
ghost config set accept-key ctrl-g

# Adjust confidence threshold
ghost config set local-confidence-threshold 0.5
```

### Manual Config Edit

Edit `~/.local/share/ghost/config.toml`:

```toml
max_disk_mb = 1000
accept_key = "tab"
local_confidence_threshold = 0.6
remote_llm_enabled = false
telemetry_enabled = false
```

---

## Testing

### Unit Tests

```bash
# Run all tests
cargo test --workspace

# Run tests with output
cargo test --workspace -- --nocapture

# Run specific test
cargo test test_end_to_end_workflow
```

### Integration Testing

```bash
# Test redaction
ghost why "export AWS_SECRET_ACCESS_KEY=test123"
# Should show redacted version

# Test compaction
ghost compact --stats

# Test memory pack
ghost pack -o /tmp/test.pack --since 7
ghost load /tmp/test.pack
```

### Performance Benchmarking

```bash
# Time command recording
time (for i in {1..100}; do echo "test$i" > /dev/null; done)

# Check database size growth
watch -n 1 'ghost status'
```

---

## Troubleshooting

### Daemon Won't Start

```bash
# Check if socket exists
ls -la $XDG_RUNTIME_DIR/ghost-shell.sock

# Remove stale socket
rm $XDG_RUNTIME_DIR/ghost-shell.sock
ghost on

# Check logs (if daemon supports logging)
RUST_LOG=debug ghostd
```

### Shell Integration Not Working

```bash
# Verify hook is sourced
grep ghost ~/.bashrc    # for bash
grep ghost ~/.zshrc     # for zsh

# Manually source
source ~/.config/ghost/ghost.bash

# Check for conflicts
echo $PROMPT_COMMAND  # bash
print -l $precmd_functions  # zsh
```

### Database Issues

```bash
# Check database location
ls -lh ~/.local/share/ghost/commands.db

# Reset database (WARNING: deletes all data)
ghost off
rm ~/.local/share/ghost/commands.db
ghost on
```

### High Memory Usage

```bash
# Run compaction
ghost compact --stats

# Reduce history
ghost forget --days 30 --yes

# Check database size
du -sh ~/.local/share/ghost/
```

---

## Uninstallation

```bash
# Automated (preserves data by default)
./uninstall.sh

# Manual
ghost off
rm ~/.local/bin/ghost
rm ~/.local/bin/ghostd
rm -rf ~/.config/ghost
rm -rf ~/.local/share/ghost  # WARNING: deletes all data
```

---

## Platform-Specific Notes

### macOS

- Daemon runs in user space (no sudo needed)
- Socket location: `/tmp/ghost-shell.sock` (no XDG_RUNTIME_DIR)
- Optimize for M1/M2: `RUSTFLAGS="-C target-cpu=native"`

### Linux

- Recommended: Use XDG_RUNTIME_DIR for socket
- systemd integration (optional):

```bash
# Create systemd service
cat > ~/.config/systemd/user/ghost-shell.service <<EOF
[Unit]
Description=Ghost-Shell Daemon

[Service]
ExecStart=%h/.local/bin/ghostd
Restart=on-failure

[Install]
WantedBy=default.target
EOF

systemctl --user daemon-reload
systemctl --user enable ghost-shell
systemctl --user start ghost-shell
```

### WSL (Windows)

- Works in WSL2 (not WSL1)
- Ensure Linux subsystem is updated
- Socket path: `/tmp/ghost-shell.sock`

---

## Security Checklist

Before deployment in production:

- [ ] Review secret redaction patterns in `~/.config/ghost/redact.toml`
- [ ] Test with `ghost inspect` to verify secrets are redacted
- [ ] Ensure daemon refuses to run as root
- [ ] Verify file permissions: `ls -la ~/.local/share/ghost/`
- [ ] Test memory pack encryption (when implemented in Q2)
- [ ] Review audit log: `ghost log`

---

## Performance Tuning

### For Low-End Systems

```bash
# Reduce max disk usage
ghost config set max-disk-mb 100

# Shorter retention
ghost forget --days 90 --yes

# Disable context extraction (edit daemon source)
# Set k8s_context extraction to None
```

### For High-Volume Users

```bash
# Increase disk quota
ghost config set max-disk-mb 2000

# More frequent compaction
# Add cron job:
0 */6 * * * /Users/surajpandey/.local/bin/ghost compact
```

---

## Next Steps

1. **Use normally** - Ghost learns from your workflow
2. **Export knowledge** - `ghost pack` before major system changes
3. **Share with team** - Export packs for collaborative memory
4. **Monitor** - `ghost status` to check growth
5. **Maintain** - Run `ghost compact` monthly

---

## Getting Help

- **Documentation**: `ghost --help`
- **Specific command**: `ghost <command> --help`
- **Logs**: `RUST_LOG=debug ghostd` (for debugging)
- **Report issues**: GitHub Issues

---

## Next Release (Q2 2026)

Planned features:
- Vector embeddings (nomic-embed-text)
- Age encryption for memory packs
- SOPS integration for enterprise
- Plugin system (WASM)
- Web dashboard (optional)

---

**Happy shell learning!** 🚀
