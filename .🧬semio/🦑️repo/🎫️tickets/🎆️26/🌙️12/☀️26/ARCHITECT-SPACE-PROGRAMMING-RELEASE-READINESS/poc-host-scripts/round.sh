#!/bin/bash
# 🔁️ Compile and verify one retained Architect proof through the repository owner.
set -eu
here="$(cd "$(dirname "$0")" && pwd)"
exec repo tools exec --light python3 -- "$here/round.py" "$@"
