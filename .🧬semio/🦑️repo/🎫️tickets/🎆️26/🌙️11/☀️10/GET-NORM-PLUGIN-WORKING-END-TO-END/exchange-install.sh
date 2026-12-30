#!/bin/sh
# 🔀️ Takes the norm import/export into the frozen tree: `sh exchange-install.sh --check | --go | --back`.
# 🪶️ Not wrapped in a capacity run: the script itself is small and `repo cargo` books its own memory.
here=$(cd "$(dirname "$0")" && pwd) && cd "$here/../../../../../../.." || exit 1
exec .venv/bin/python -I -B -u "$here/exchange-install.py" "$@"
