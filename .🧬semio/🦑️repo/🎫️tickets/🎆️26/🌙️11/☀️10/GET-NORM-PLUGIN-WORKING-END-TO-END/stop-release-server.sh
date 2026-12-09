#!/bin/sh
ticket=$(cd "$(dirname "$0")" && pwd)
pid_file="$ticket/🗑️generated/release-server.pid"
pid=${1:-$(cat "$pid_file" 2>/dev/null)}
case "$pid" in
  ""|*[!0-9]*) exit 0 ;;
esac
command=$(ps -ww -p "$pid" -o command= 2>/dev/null) || exit 0
case "$command" in
  *"repo capacity run "*" $ticket/serve-play-native.ts"*) ;;
  *) exit 1 ;;
esac
pkill -TERM -P "$pid" 2>/dev/null; kill -TERM "$pid" 2>/dev/null
n=0; while curl -s -o /dev/null --max-time 2 http://127.0.0.1:6053/ && [ $n -lt 30 ]; do n=$((n+1)); sleep 2; done
curl -s -o /dev/null --max-time 2 http://127.0.0.1:6053/ && { echo "6053 still serving"; exit 1; }
[ "$(cat "$pid_file" 2>/dev/null)" != "$pid" ] || rm -f "$pid_file"
echo "6053 stopped"
