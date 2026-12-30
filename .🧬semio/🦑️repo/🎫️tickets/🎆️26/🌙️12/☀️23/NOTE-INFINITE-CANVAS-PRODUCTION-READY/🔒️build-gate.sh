#!/bin/sh
# 🔒️ Runs one cargo command of the note lanes in the machine-wide cargo queue: sh 🔒️build-gate.sh <log name> <cargo arguments...>
here="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
queue="$here/../../../🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/cargo-gate.sh"
case "$1:$2" in
  repo:*|*:repo|*:cargo) echo "usage: build-gate.sh <log name> check|test|clippy <cargo arguments>" >&2; exit 64 ;;
esac
name="note-$1"
shift
exec sh "$queue" "$name" "$@"
