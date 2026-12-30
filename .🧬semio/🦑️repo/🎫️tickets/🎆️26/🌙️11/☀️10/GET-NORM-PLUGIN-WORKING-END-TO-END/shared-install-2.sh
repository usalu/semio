#!/bin/sh
# 📦️ The shared installation after the first round: `sh shared-install-2.sh --check | --go | --back` (--go needs a green --check of the same patches).
here=$(cd "$(dirname "$0")" && pwd) && cd "$here/../../../../../../.." || exit 1
exec repo capacity run --memory=900 --cpu=1 -- .venv/bin/python -I -B -u "$here/shared-install-2.py" "$@"
