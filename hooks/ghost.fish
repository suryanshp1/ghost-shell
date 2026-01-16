#!/usr/bin/env fish
# Ghost-Shell fish integration
# Source this file in your ~/.config/fish/config.fish

# Configuration
set -g GHOST_SOCKET (string replace -r '^$' '/tmp' -- $XDG_RUNTIME_DIR)/ghost-shell.sock
set -g _ghost_command_start_time 0

# Send command to ghost daemon
function _ghost_send_command
    set -l cmd $argv[1]
    set -l exit_code $argv[2]
    set -l duration $argv[3]
    set -l cwd $PWD
    set -l timestamp (date +%s)
    
    if not test -S $GHOST_SOCKET
        return
    end
    
    set -l json_payload "{\"CommandExecuted\":{\"command\":\"$cmd\",\"exit_code\":$exit_code,\"duration_ms\":$duration,\"cwd\":\"$cwd\",\"timestamp\":$timestamp}}"
    
    echo $json_payload | nc -U $GHOST_SOCKET -w 1 2>/dev/null
end

# Get suggestions from ghost
function _ghost_get_suggestions
    set -l cmd $argv[1]
    set -l cwd $PWD
    
    if not test -S $GHOST_SOCKET
        return
    end
    
    # Extract context
    set -l git_branch (git rev-parse --abbrev-ref HEAD 2>/dev/null; or echo "null")
    set -l k8s_context (kubectl config current-context 2>/dev/null; or echo "null")
    set -l time_of_day (date +%H)
    
    set -l git_field (test "$git_branch" != "null"; and echo "\"git_branch\":\"$git_branch\""; or echo "\"git_branch\":null")
    set -l k8s_field (test "$k8s_context" != "null"; and echo "\"k8s_context\":\"$k8s_context\""; or echo "\"k8s_context\":null")
    
    set -l json_payload "{\"GetSuggestions\":{\"command\":\"$cmd\",\"context\":{\"cwd\":\"$cwd\",$git_field,$k8s_field,\"time_of_day\":$time_of_day,\"recent_errors\":[]}}}"
    
    echo $json_payload | nc -U $GHOST_SOCKET -w 1 2>/dev/null
end

# Hook before command execution
function _ghost_preexec --on-event fish_preexec
    set -g _ghost_command_start_time (date +%s%3N)
end

# Hook after command execution
function _ghost_postexec --on-event fish_postexec
    set -l cmd $argv[1]
    set -l exit_code $status
    
    # Skip if command is empty or is a ghost command
    if test -z "$cmd"; or string match -q 'ghost*' $cmd
        return
    end
    
    # Calculate duration
    set -l end_time (date +%s%3N)
    set -l duration (math $end_time - $_ghost_command_start_time)
    
    # Send to ghost daemon
    _ghost_send_command "$cmd" $exit_code $duration
    
    # Get suggestions if command failed
    if test $exit_code -ne 0
        _ghost_show_suggestions "$cmd"
    end
end

# Show inline suggestions
function _ghost_show_suggestions
    set -l cmd $argv[1]
    set -l response (_ghost_get_suggestions "$cmd")
    
    if test -z "$response"
        return
    end
    
    # Parse JSON response (simplified)
    set -l suggestion (echo $response | grep -o '"command":"[^"]*"' | head -1 | cut -d'"' -f4)
    
    if test -n "$suggestion"
        set_color 777
        echo "[Ghost] $suggestion [Tab↵]"
        set_color normal
    end
end

# Ctrl-G to accept suggestion
bind \cg accept-autosuggestion

echo "Ghost-Shell fish integration loaded. Daemon status:"
if test -S $GHOST_SOCKET
    set_color green
    echo "  ✓ Connected to ghost daemon"
    set_color normal
else
    set_color yellow
    echo "  ⚠ Daemon not running. Start with: ghost on"
    set_color normal
end
