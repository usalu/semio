#!/bin/sh
# 🚦️ Runs a test or check of this ticket in turn, up to three beside each other when memory allows: sh one-at-a-time.sh <command> [arguments…]
exec python3 -I "$(cd "$(dirname "$0")" && pwd)/one-at-a-time.py" "$@"
