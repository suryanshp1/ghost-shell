#!/usr/bin/env bash
# Ghost-Shell bash integration
# Source this file in your ~/.bashrc

# Configuration
GHOST_SOCKET="${XDG_RUNTIME_DIR:-/tmp}/ghost-shell.sock"
GHOST_ACCEPT_KEY="${GHOST_ACCEPT_KEY:-tab}"

# Track last command for ghost
_ghost_last_command=""
_ghost_last_exit_code=0
_ghost_command_start_time=0

# Send command to ghost daemon
_ghost_send_command() {
    local cmd="$1"
    local exit_code="$2"
    local duration="$3"
    local cwd="$PWD"
    local timestamp=$(date +%s)
    
    if [[ ! -S "$GHOST_SOCKET" ]]; then
        return
    fi
    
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
    
    if [[ ! -S "$GHOST_SOCKET" ]]; then
        return
    fi
    
    # Extract context
    local git_branch=$(git rev-parse --abbrev-ref HEAD 2>/dev/null || echo "null")
    local k8s_context=$(kubectl config current-context 2>/dev/null || echo "null")
    local time_of_day=$(date +%H)
    
    local json_payload=$(cat <<EOF
{
  "GetSuggestions": {
    "command": "$cmd",
    "context": {
      "cwd": "$cwd",
      "git_branch": $([ "$git_branch" != "null" ] && echo "\"$git_branch\"" || echo "null"),
      "k8s_context": $([ "$k8s_context" != "null" ] && echo "\"$k8s_context\"" || echo "null"),
      "time_of_day": $time_of_day,
      "recent_errors": []
    }
  }
}
EOF
)
    
    echo "$json_payload" | nc -U "$GHOST_SOCKET" -w 1 2>/dev/null || true
}

# Record command start time
_ghost_preexec() {
    _ghost_command_start_time=$(($(date +%s) * 1000))
}

# Hook after command execution
_ghost_precmd() {
    local last_exit=$?
    local cmd=$(history 1 | sed 's/^[ ]*[0-9]*[ ]*//')
    
    # Skip if command is empty or is a ghost command
    if [[ -z "$cmd" ]] || [[ "$cmd" =~ ^ghost ]]; then
        return
    fi
    
    # Calculate duration
    local end_time=$(($(date +%s) * 1000))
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
    
    if [[ -z "$response" ]]; then
        return
    fi
    
    # Parse JSON response (simplified - in production use jq)
    local suggestion=$(echo "$response" | grep -o '"command":"[^"]*"' | head -1 | cut -d'"' -f4)
    
    if [[ -n "$suggestion" ]]; then
        echo -e "\033[2m[Ghost] $suggestion [Tab↵]\033[0m"
    fi
}

# Set up prompt command
if [[ -z "$PROMPT_COMMAND" ]]; then
    PROMPT_COMMAND="_ghost_precmd"
else
    PROMPT_COMMAND="$PROMPT_COMMAND; _ghost_precmd"
fi

# Trap DEBUG for preexec emulation
trap '_ghost_preexec' DEBUG

# Make suggestion accept work with Tab (basic implementation)
# Note: Full implementation would require more sophisticated readline integration
bind -x '"\C-g": echo "Ghost accept not yet implemented"'

echo "Ghost-Shell bash integration loaded. Daemon status:"
if [[ -S "$GHOST_SOCKET" ]]; then
    echo "  ✓ Connected to ghost daemon"
else
    echo "  ⚠ Daemon not running. Start with: ghost on"
fi
