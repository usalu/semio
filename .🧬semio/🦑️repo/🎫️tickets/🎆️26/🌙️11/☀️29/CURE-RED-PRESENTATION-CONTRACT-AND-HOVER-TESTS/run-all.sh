#!/usr/bin/env bash
T="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
export RUN_NAME=all TAIL=30
exec "$T/retry-run.sh" $(tr '\n' ' ' < "$T/🗑️generated/mods.txt")
