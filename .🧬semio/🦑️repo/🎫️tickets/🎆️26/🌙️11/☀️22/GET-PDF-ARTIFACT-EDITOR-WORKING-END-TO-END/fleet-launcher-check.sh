#!/bin/sh
# 🚀️ Builds the current launcher into the ticket's generated folder (never installs it) and runs its foreign-state tests.
T="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"; L="🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📦️packages/🐹️go"
repo tools exec go -- build -C "$L/📦️main" -o "$T/🗑️generated/launcher-check" . ; echo "BUILD $?"
repo run @semio-tech/repo-launcher-go:test -- -run TestWorkspaceForeignState; echo "TEST $?"
