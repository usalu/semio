#!/bin/sh
# 🛟️ booked.sh <megabytes> <cpu> <command …>: runs a command under `repo capacity run`; while the shared store (NFS, 192.168.178.70) does not answer, every `repo` call hangs in the kernel, so the command then runs directly as soon as this Mac has its memory free.
# `booked.sh --store` only answers: exit 0 when the store answers.
store() { mount | grep -q ' on /Volumes/semio-store ' || return 0; nc -z -G 2 192.168.178.70 2049 2>/dev/null; }
[ "${1:-}" != --store ] || { store; exit; }
memory=$1; cpu=$2; shift 2
if store; then exec repo capacity run --memory="$memory" --cpu="$cpu" --language=en -- "$@"; fi
echo "[booked] the shared store does not answer: running without a booking, $memory MB wanted" >&2
total=$(($(sysctl -n hw.memsize) / 1048576))
while :; do free=$(memory_pressure | tail -1 | grep -oE '[0-9]+'); [ $((total * free / 100)) -ge $((memory + 3500)) ] && break; sleep 4; done
exec "$@"
