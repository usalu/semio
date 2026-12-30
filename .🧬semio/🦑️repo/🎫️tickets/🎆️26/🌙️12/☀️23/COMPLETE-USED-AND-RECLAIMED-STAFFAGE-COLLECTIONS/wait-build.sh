#!/bin/bash
# ⏳️ Waits up to 9.5 minutes for the site build and prints its last meaningful lines: wait-build.sh
L="/tmp/K/🗑️generated/release/build.log"; for _ in $(seq 1 38); do grep -q 'ended with exit code' "$L" && break; sleep 15; done; grep -v '"stage"\|remains active\|still running\|still working' "$L" | tail -${1:-4} | cut -c1-260; date +%H:%M
