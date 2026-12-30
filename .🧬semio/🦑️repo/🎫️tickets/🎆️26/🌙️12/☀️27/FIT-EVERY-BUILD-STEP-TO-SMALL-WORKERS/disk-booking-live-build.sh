#!/bin/sh
export SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_REPO_CHANGES=off
# 🏗️ One real build on this hub under the disk booking as it is live now; ends by itself after 25 minutes.
T="$HOME/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS"
gib() { df -g /System/Volumes/Data | tail -1 | awk '{print $4}'; }
echo "free $(gib) GiB"; [ "$(gib)" -ge 30 ] || { echo "less than 30 GiB free, nothing ran"; exit 7; }
cd "$HOME/Documents/semio" || exit 8; date
perl -e 'alarm 1500; exec @ARGV' "$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun" "$T/disk-booking-real-build.ts" "$PWD" "${1:-semio-framework-tool-run}"; echo "[check] real build: exit $?"; date; echo "free $(gib) GiB"
