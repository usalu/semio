#!/usr/bin/env bash
cd "$(dirname "$0")"
for i in $(seq 1 14); do bun queue-size.ts >> "🗑️generated/drain-after2.jsonl" 2>&1; sleep 150; done
