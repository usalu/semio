#!/usr/bin/env bash
# 🔗️ Waits for a type-check log to end, then runs the retained tests of the same package only when the check passed. Usage: m2d13-after-check.sh <check log> <test log> <package dir>
set -u
package=$(realpath -m "$3")
tests=$(realpath -m "$2")
[ -f "$package/Cargo.toml" ] || { echo "no package at $package"; exit 66; }
until grep -q "^check exit" "$1" 2>/dev/null; do sleep 5; done
grep -q "^check exit 0" "$1" || exit 1
cd "$(dirname "$0")"
NAT_JOBS=2 exec ./nat-native-tests.sh "$tests" 2500 --manifest-path "$package/Cargo.toml" --features testkit --test retained-mutation -- --test-threads=1 --nocapture
