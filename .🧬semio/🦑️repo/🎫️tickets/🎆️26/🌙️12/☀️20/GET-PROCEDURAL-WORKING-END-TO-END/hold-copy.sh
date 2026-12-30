#!/bin/bash
# 🔒️ Keeps a frozen copy from being collected while this process lives. Usage: hold-copy.sh <copy>
holder="$(dirname "$1")/.holders/$(basename "$1")"; mkdir -p "$holder"; : > "$holder/$$"; trap 'rm -f "$holder/$$"' EXIT; while [ -d "$1" ]; do sleep 60; done
