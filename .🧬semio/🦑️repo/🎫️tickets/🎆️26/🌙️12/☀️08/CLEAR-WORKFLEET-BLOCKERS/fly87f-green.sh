#!/bin/zsh
cd /Users/ueli/Documents/semio || exit 2
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/🗑️generated/fly83"
export SEMIO_LANGUAGE=en SEMIO_REPO_SELF_REINSTALL=off
until /usr/bin/grep -q DONE "$G/g87e.status" 2>/dev/null; do sleep 15; done
repo cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-cli --lib admitted_tool_returns_while_detached > "$G/g87f-exec.txt" 2>&1; echo "$(date +%H:%M) exec-alone rc=$? $(/usr/bin/grep -aE '^test result' $G/g87f-exec.txt | head -2 | tr '\n' ' ')" > "$G/g87f.status"
