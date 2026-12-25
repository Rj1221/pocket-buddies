#!/bin/bash
# Claude Code hook: turns a hook payload (stdin) into one word for the desktop pet.
# Usage: pet-hook.sh working|permission|done|tool_ok|tool_failed
# Starts no other programs, and never writes the prompt or command anywhere.
inbox="$HOME/.desktop-pet"
[ -d "$inbox" ] || exit 0
# $(<...) reads in blocks; the read builtin takes a pipe one byte at a time, too slow for big output.
payload=$(</dev/stdin)
event="$1"

# Look only at the command that ran, not at its output.
command_text=''
# The command is a JSON string, so it may hold escaped quotes such as echo \"hi\".
command_pattern='"command":[[:space:]]*"(([^"\\]|\\.)*)"'
[[ $payload =~ $command_pattern ]] && command_text="${BASH_REMATCH[1]}"
test_run='(npm( run)? test|cargo test|jest|pytest)'

failure='([1-9][0-9]* (failed|failing)|test result: FAILED)'

case "$event" in
  tool_ok)
    if [[ $command_text == *'git commit'* ]]; then event=commit
    # A piped test run exits 0 even when tests fail, so read the failure count too.
    elif [[ $command_text =~ $test_run && $payload =~ $failure ]]; then event=fail
    elif [[ $command_text =~ $test_run ]]; then event=pass
    else exit 0
    fi
    ;;
  tool_failed)
    [[ $command_text =~ $test_run ]] || exit 0
    event=fail
    ;;
esac
printf '%s\n' "$event" >> "$inbox/events"
exit 0
