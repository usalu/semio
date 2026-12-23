#!/bin/bash
# Submits one fleet operation when the replica cut is fresh, taking turns with other callers. See fleet-turns.py.
exec python3 "$(cd "$(dirname "$0")" && pwd)/fleet-turns.py" "$@"
