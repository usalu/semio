#!/usr/bin/env bash
# ⏭️ Starts the 2D comparison as soon as the official browser build has ended, whatever its result.
set -u
ticket=$(cd "$(dirname "$0")" && pwd); g=$ticket/🗑️generated
until grep -aq '^exit [0-9]' "$g/off13b-build.log"; do sleep 5; done
NAT_JOBS=2 exec "$ticket/nat-native-tests.sh" "$g/em12c-16.log" 2500 --manifest-path "$g/m2d13s7-pkg/Cargo.toml" --features testkit --test retained-mutation -- --test-threads=1 --nocapture
