#!/bin/sh
here="$(cd "$(dirname "$0")" && pwd)"
ws="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d"
name="$1"; shift
mkdir -p "$here/🗑️generated/ws29b"
sh "$here/ws19-run.sh" "$ws" "$here/🗑️generated/ws29b/$name.txt" "$@"
