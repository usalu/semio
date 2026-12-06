#!/bin/sh
ticket=$(cd "$(dirname "$0")" && pwd)
pid=$(cat "$ticket/🗑️generated/release-server.pid" 2>/dev/null) || exit 0
pkill -TERM -P "$pid" 2>/dev/null; kill -TERM "$pid" 2>/dev/null
n=0; while curl -s -o /dev/null --max-time 2 http://127.0.0.1:6053/ && [ $n -lt 30 ]; do n=$((n+1)); sleep 2; done
curl -s -o /dev/null --max-time 2 http://127.0.0.1:6053/ && { echo "6053 still serving"; exit 1; }
echo "6053 stopped"
