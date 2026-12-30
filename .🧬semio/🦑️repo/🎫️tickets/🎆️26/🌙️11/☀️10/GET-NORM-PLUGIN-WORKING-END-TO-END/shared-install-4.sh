#!/bin/sh
# 📦️ The fourth shared installation: `sh shared-install-4.sh --check | --go | --back` (--go needs a green --check of the same patches).
here=$(cd "$(dirname "$0")" && pwd) && cd "$here/../../../../../../.." || exit 1
exec repo capacity run --memory=900 --cpu=1 -- .venv/bin/python -I -B -u "$here/shared-install-4.py" "$@"
