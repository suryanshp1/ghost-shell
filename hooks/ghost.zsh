#!/usr/bin/env zsh
# Ghost-Shell zsh integration
# Source this file in your ~/.zshrc

# Configuration
GHOST_SOCKET="${XDG_RUNTIME_DIR:-/tmp}/ghost-shell.sock"
GHOST_ACCEPT_KEY="${GHOST_ACCEPT_KEY:-tab}"

# Track command timing
typeset -g _ghost_command_start_time=0

# Send command to ghost daemon
_ghost_send_command() {
    local cmd="$1"
    local exit_code="$2"
    local duration="$3"
    local cwd="$PWD"
    local timestamp=$(date +%s)
    
    [[ ! -S "$GHOST_SOCKET" ]] && return
    
    local json_payload=$(cat <<EOF
{
  "CommandExecuted": {
    "command": "$cmd",
    "exit_code": $exit_code,
    "duration_ms": $duration,
    "cwd": "$cwd",
    "timestamp": $timestamp
  }
}
EOF
)
    
    echo "$json_payload" | nc -U "$GHOST_SOCKET" -w 1 2>/dev/null || true
}

# Get suggestions from ghost
_ghost_get_suggestions() {
    local cmd="$1"
    local cwd="$PWD"
    
    [[ ! -S "$GHOST_SOCKET" ]] && return
    
    # Extract context
    local git_branch=$(git rev-parse --abbrev-ref HEAD 2>/dev/null)
    local k8s_context=$(kubectl config current-context 2>/dev/null)
    local time_of_day=$(date +%H)
    
    local json_payload=$(cat <<EOF
{
  "GetSuggestions": {
    "command": "$cmd",
    "context": {
      "cwd": "$cwd",
      "git_branch": $([ -n "$git_branch" ] && echo "\"$git_branch\"" || echo "null"),
      "k8s_context": $([ -n "$k8s_context" ] && echo "\"$k8s_context\"" || echo "null"),
      "time_of_day": $time_of_day,
      "recent_errors": []
    }
  }
}
EOF
)
    
    echo "$json_payload" | nc -U "$GHOST_SOCKET" -w 1 2>/dev/null
}

# Pre-execution hook
_ghost_preexec() {
    _ghost_command_start_time=$(date +%s%3N)
}

# Post-execution hook
_ghost_precmd() {
    local last_exit=$?
    local cmd="$1"
    
    # Skip if command is empty or is a ghost command
    [[ -z "$cmd" ]] || [[ "$cmd" =~ ^ghost ]] && return
    
    # Calculate duration
    local end_time=$(date +%s%3N)
    local duration=$((end_time - _ghost_command_start_time))
    
    # Send to ghost daemon
    _ghost_send_command "$cmd" "$last_exit" "$duration"
    
    # Get suggestions if command failed
    if [[ $last_exit -ne 0 ]]; then
        _ghost_show_suggestions "$cmd"
    fi
}

# Show inline suggestions
_ghost_show_suggestions() {
    local cmd="$1"
    local response=$(_ghost_get_suggestions "$cmd")
    
    [[ -z "$response" ]] && return
    
    # Parse JSON response (simplified)
    local suggestion=$(echo "$response" | grep -o '"command":"[^"]*"' | head -1 | cut -d'"' -f4)
    
    if [[ -n "$suggestion" ]]; then
        print -P "%F{240}[Ghost] $suggestion [Tab↵]%f"
    fi
}

# Register hooks
autoload -Uz add-zsh-hook
add-zsh-hook preexec _ghost_preexec
add-zsh-hook precmd _ghost_precmd

# Ctrl-G to accept suggestion (basic implementation)
bindkey '^G' accept-line

print -P "Ghost-Shell zsh integration loaded. Daemon status:"
if [[ -S "$GHOST_SOCKET" ]]; then
    print -P "  %F{green}✓%f Connected to ghost daemon"
else
    print -P "  %F{yellow}⚠%f Daemon not running. Start with: ghost on"
fi
