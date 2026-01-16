# Ghost-Shell

> Your local, privacy-first shell companion that turns bash history into actionable institutional memory.

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-1.78%2B-orange.svg)](https://www.rust-lang.org/)

## Features

- **🔒 Privacy-First**: All data stays local on your machine - nothing sent to the cloud
- **🧠 Smart Suggestions**: Predicts what command you need next based on history
- **🔁 Loop Detection**: Recognizes multi-step workflows and offers to run the full sequence
- **🛡️ Secret Redaction**: 3-layer defense (gitleaks patterns + entropy + custom) to never store secrets
- **⚡ Fast**: ≤100ms prediction latency, minimal memory footprint
- **🎯 Context-Aware**: Understands your current directory, git branch, k8s context
- **🤝 Team Sharing**: Export/import encrypted memory packs (optional, opt-in)
- **🔌 Multi-Shell**: bash, zsh, fish supported out of the box

## Quick Setup

### 1. Build & Install
```bash
# Install Rust (if not installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# Build ghost-shell
cd ghost-shell
cargo build --release

# Install binaries
cp target/release/{ghost,ghostd} ~/.local/bin/
```

### 2. Configure Shell Integration
```bash
# Run setup script
./setup-shell.sh

# Restart your shell
exec $SHELL
```

### 3. Start Using
```bash
# Start daemon
ghost on

# Verify it's working
ghost status

# Use your shell normally - ghost learns automatically!
# After running some commands, check:
ghost why "your-command"
```

## Detailed Installation

### Option 1: Build from Source

```bash
# Install Rust if you haven't already
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Clone and build
git clone https://github.com/ghost-shell/ghost-shell.git
cd ghost-shell
cargo build --release

# Install binaries
cp target/release/{ghost,ghostd} ~/.local/bin/

# Run installation script to set up shell hooks
./install.sh
```

### Option 2: Pre-built Binaries (Coming Soon)

Pre-built binaries for Linux and macOS will be available in GitHub Releases.

## Usage

### Basic Commands

```bash
# Daemon management
ghost on          # Start the daemon
ghost off         # Stop the daemon
ghost status      # Check daemon status

# Configuration
ghost config show                    # Show all config
ghost config set max-disk-mb 1000    # Set disk limit
ghost config set accept-key tab      # Set accept key (tab or ctrl-g)

# Memory management
ghost forget --days 90 --yes        # Delete commands older than 90 days
ghost compact                       # Manually trigger compaction
```

### How It Works

1. **Ghost learns** as you use your shell - no special syntax needed
2. When you run a command, ghost records:
   - The command (with secrets redacted)
   - Exit code and duration
   - Context (cwd, git branch, k8s context, time of day)
   - What command came next

3. Ghost builds a **temporal graph** of your command patterns
4. When appropriate, ghost **suggests** the next command
5. Accept with **Tab** or **Ctrl-G**, ignore to teach ghost it was wrong

### Example Session

```bash
$ kubectl get pods -n production
NAME                          READY   STATUS    RESTARTS   AGE
api-server-7f9c8d5b4-x2k9m   0/1     Error     3          5m

# Ghost suggests what you usually do next:
[Ghost] kubectl logs api-server-7f9c8d5b4-x2k9m -n production [Tab↵]

$ kubectl logs api-server-7f9c8d5b4-x2k9m -n production
Error: database connection timeout

# Ghost remembers this failure pattern from last week:
[Ghost] kubectl describe pod api-server-7f9c8d5b4-x2k9m -n production [Tab↵]
```

## Configuration

Configuration is stored in `~/.local/share/ghost/config.toml`:

```toml
max_disk_mb = 500                    # Disk quota (triggers auto-compaction)
accept_key = "tab"                   # Accept key: "tab" or "ctrl-g"
local_confidence_threshold = 0.6     # Min confidence to show suggestions
remote_llm_enabled = false           # Use remote LLM fallback
telemetry_enabled = false            # Share anonymous metrics
```

## Security & Privacy

- **Local-only storage**: `~/.local/share/ghost/` - nothing leaves your machine
- **One-way hashing**: Commands hashed with Blake3, not reversible
- **Secret redaction**: 3-layer defense:
  1. Gitleaks patterns (AWS keys, GitHub PATs, JWTs, etc.)
  2. Entropy analysis (detects high-randomness strings)
  3. User-defined custom patterns
- **Audit mode**: `ghost inspect <cmd_id>` shows what was stored vs redacted
- **Encrypted sharing**: Memory packs use age (X25519) encryption
- **Unprivileged daemon**: Refuses to run as root

## Architecture

```mermaid
flowchart TB
    subgraph Shell["Shell Layer"]
        Bash["Bash Hook<br/>(PROMPT_COMMAND)"]
        Zsh["Zsh Hook<br/>(precmd/preexec)"]
        Fish["Fish Hook<br/>(fish_postexec)"]
    end
    
    subgraph IPC["Inter-Process Communication"]
        Socket["Unix Domain Socket<br/>$XDG_RUNTIME_DIR/ghost-shell.sock"]
    end
    
    subgraph Daemon["Ghost Daemon (ghostd)"]
        direction TB
        Server["Tokio Async Server<br/>(handles connections)"]
        
        subgraph Pipeline["Command Pipeline"]
            Redactor["Secret Redactor<br/>• Gitleaks patterns<br/>• Entropy analysis<br/>• Custom regex"]
            Context["Context Extractor<br/>• cwd, git branch<br/>• k8s context<br/>• time of day"]
            Hash["Blake3 Hasher<br/>(one-way hash)"]
        end
        
        subgraph Engine["Prediction Engine"]
            Graph["Graph Search<br/>(petgraph)"]
            Scorer["Context Scorer<br/>• cwd boost: 1.3×<br/>• git boost: 1.2×<br/>• time boost: 1.1×<br/>• age penalty: 0.99^days"]
            Learning["Learning System<br/>• Accept: +0.2<br/>• Reject: -0.1"]
        end
        
        Server --> Redactor
        Redactor --> Context
        Context --> Hash
        Hash --> Graph
        Graph --> Scorer
        Scorer --> Learning
    end
    
    subgraph Storage["Storage Layer"]
        DB["SQLite Database<br/>commands.db"]
        
        subgraph Tables["Tables"]
            Commands["commands<br/>(nodes)"]
            Edges["edges<br/>(graph)"]
            Meta["metadata<br/>(config)"]
        end
        
        DB --> Commands
        DB --> Edges
        DB --> Meta
    end
    
    subgraph CLI["CLI Tool (ghost)"]
        OnOff["on/off/status"]
        Config["config"]
        Future["pack/load/teach<br/>(coming soon)"]
    end
    
    Bash -->|JSON via socket| Socket
    Zsh -->|JSON via socket| Socket
    Fish -->|JSON via socket| Socket
    
    Socket <-->|async I/O| Server
    
    Learning -->|store| DB
    Graph -->|query| DB
    
    CLI -->|control| Socket
    
    Scorer -.->|suggestions| Socket
    Socket -.->|display| Shell
    
    classDef shellStyle fill:#e1f5ff,stroke:#0077b6,stroke-width:2px
    classDef daemonStyle fill:#fff3cd,stroke:#f59e0b,stroke-width:2px
    classDef storageStyle fill:#d1f2eb,stroke:#059669,stroke-width:2px
    classDef cliStyle fill:#fce7f3,stroke:#db2777,stroke-width:2px
    
    class Bash,Zsh,Fish,Shell shellStyle
    class Server,Redactor,Context,Hash,Graph,Scorer,Learning,Pipeline,Engine,Daemon daemonStyle
    class DB,Commands,Edges,Meta,Tables,Storage storageStyle
    class OnOff,Config,Future,CLI cliStyle
```

### Data Flow

1. **Command Execution**: Shell hook captures command + context → sends JSON to daemon
2. **Processing**: Daemon redacts secrets → extracts context → hashes command → stores in graph
3. **Prediction**: On query, daemon traverses graph → applies context boosting → returns top suggestions
4. **Learning**: User accepts/rejects → daemon adjusts edge weights → improves future predictions

## Development

```bash
# Build
cargo build

# Run tests
cargo test

# Run daemon in debug mode
RUST_LOG=debug cargo run --bin ghostd

# Run CLI
cargo run --bin ghost -- status
```

## Roadmap

- [x] **Q1 2026**: MVP with core functionality
- [ ] **Q2 2026**: Public beta, fish shell support
- [ ] **Q3 2026**: v1.0 release, plugin API (WASM)
- [ ] **Q4 2026**: Enterprise features, SOC-2 certification

See [PRD v1.0](docs/prd_v1.0.md) for detailed roadmap.

## Contributing

Contributions welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) first.

## License

MIT License - see [LICENSE](LICENSE) for details.

## FAQ

**Q: Does ghost send my commands to the cloud?**  
A: No. Everything stays local unless you explicitly export a memory pack.

**Q: How much disk space does ghost use?**  
A: ~20MB for typical 1-year history. Auto-compaction at 1GB (configurable).

**Q: Can I disable ghost for specific commands?**  
A: Yes, commands starting with space (` command`) are not recorded.

**Q: What if ghost suggests the wrong command?**  
A: Just ignore it. Ghost learns from rejections and will adjust edge weights.

**Q: Can I use ghost on multiple machines?**  
A: Yes! Export memory packs with `ghost pack` and import with `ghost load`.

## Credits

Built with:
- [Rust](https://www.rust-lang.org/) - Core language
- [tokio](https://tokio.rs/) - Async runtime
- [rusqlite](https://github.com/rusqlite/rusqlite) - SQLite bindings
- [petgraph](https://github.com/petgraph/petgraph) - Graph algorithms
- [blake3](https://github.com/BLAKE3-team/BLAKE3) - Hashing

Inspired by [atuin](https://github.com/ellie/atuin), [fig](https://fig.io/), and [warp](https://www.warp.dev/).

---

**Made with ❤️ by the Ghost-Shell community**
