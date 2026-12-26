#!/bin/sh
# 🧊️ sh freeze-check.sh --before-build|--after-build [<tree>] [--since=<time>]: see freeze-check.py; exit 1 with the reasons.
exec python3 "$(cd "$(dirname "$0")" && pwd)/freeze-check.py" "$@"
