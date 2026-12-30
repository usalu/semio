#!/bin/sh
# 🦀️ One Cargo command over Shooting's artifact workspace inside a capacity grant. Usage (repo root): [MEMORY=<MB>] sh <this file> <log name> <cargo subcommand> [arguments]
ticket="$(cd "$(dirname "$0")" && pwd)"
log="$ticket/🗑️generated/native/$1.log"; verb="$2"; shift 2
repo --language=en capacity run --memory="${MEMORY:-768}" --cpu=6 -- repo cargo --store=shared --configuration=prototype -- "$verb" --manifest-path "✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/Cargo.toml" "$@" > "$log" 2>&1
code=$?
echo "cargo $verb exit $code ($(date +%T))" >> "$log"
exit $code
