#!/bin/sh
# 🏃️ Runs one command in the site's copy with its environment. Usage: run.sh <command> [<arguments>]
. "$(dirname "$0")/env.sh"
exec "$@"
