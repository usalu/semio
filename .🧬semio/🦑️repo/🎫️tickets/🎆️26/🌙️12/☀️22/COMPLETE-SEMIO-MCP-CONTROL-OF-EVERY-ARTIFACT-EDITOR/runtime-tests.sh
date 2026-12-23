#!/bin/sh
# 🧪️ Runs the plugin runtime, shell and db storage test packages in one queued build: sh runtime-tests.sh <log>
cd /Users/ueli/Documents/semio || exit 1
T="$(dirname "$0")"
packages=""
for p in semio-plugin-tests-12 semio-plugin-tests-12-2 semio-plugin-extension semio-plugin-host semio-plugin-host-wake semio-plugin-host-post-turn-relay semio-plugin semio-os-shell semio-os-kernel-db-io-driver semio-os-kernel-db-storage-log semio-os-kernel-db-storage-sqlite semio-os-kernel-db-storage-memory; do packages="$packages -p $p"; done
NATIVE_FIRST=1 sh "$T/native-cargo.sh" test --offline --no-fail-fast -v $packages >"$1" 2>&1
