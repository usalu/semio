#!/usr/bin/env bash
# 🚦 Waits for an exit line in m3d13-t22.log or m5d12-14.log and for the official build to stop generating browser bindings, then runs the check and the tests of the staged 2D package.
set -u
cd "$(dirname "$0")/🗑️generated"
until grep -aq '^exit' m3d13-t22.log m5d12-14.log 2>/dev/null; do sleep 10; done
while tail -c 2000 off13b-build.log 2>/dev/null | grep -aqi 'binding'; do sleep 20; done
../m2d13-check.sh ck13-11.log m2d13s7-pkg
../m2d13-after-check.sh ck13-11.log em12c-16.log m2d13s7-pkg
