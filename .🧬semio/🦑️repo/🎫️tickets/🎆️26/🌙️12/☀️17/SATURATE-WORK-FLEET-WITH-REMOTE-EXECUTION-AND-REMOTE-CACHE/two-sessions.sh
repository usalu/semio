#!/bin/bash
# two concurrent remote cargo checks on one worker; retries while the scheduler queue is full
w=$1; n=$2; out=$3
for i in $(seq 1 40); do
 env -u SEMIO_SEALED_PARTITION_PIN -u SEMIO_SEALED_PARTITION_DIGEST -u SEMIO_SEALED_PARTITION_ROOT -u SEMIO_SEALED_WORKSPACE_ROOT repo fleet run --on=$w cargo check --lib --seconds=900 --language=en 🧰️framework >> "$out" 2>&1
 grep -q "queue-timeout\|no worker could" "$out" && [ $i -lt 40 ] && ! grep -q "accepted by" "$out" || break
 sleep 20
done
