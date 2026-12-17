#!/usr/bin/env bash
T=$(cd "$(dirname "$0")" && pwd)
P="/home/deck/semio/✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d"
log="$T/🗑️generated/i5d-$1.log"; shift
NAT_JOBS=1 "$T/nat-native-tests.sh" "$log" 4000 --manifest-path "$P/Cargo.toml" -p semio-s-artifact-puzzle-5d-v1-unit-tests --lib "$@"
echo "done $?" >> "$log"
