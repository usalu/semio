#!/bin/sh
export SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_REPO_CHANGES=off
# 🏗️ One real, middle-sized build on this hub under the disk booking of the stage; ends by itself after 25 minutes.
T="$HOME/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS"; W="$HOME/.local/share/semio/bounded-mirrors/local-builds-book-disk-stage"
free=$(df -g /System/Volumes/Data | tail -1 | awk '{print $4}'); echo "free $free GiB"; [ "$free" -ge 30 ] || { echo "less than 30 GiB free, nothing ran"; exit 7; }
python3 -I "$T/trial-59-41/trial-mirror.py" "$HOME/.local/share/semio/local-builds-book-disk-stage" "$W" || exit 8
cd "$HOME/Documents/semio" || exit 8
perl -e 'alarm 1500; exec @ARGV' "$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun" "$T/disk-booking-real-build.ts" "$W" "${1:-semio-framework-tool-run}"; echo "[check] real build: exit $?"; echo "free $(df -g /System/Volumes/Data | tail -1 | awk '{print $4}') GiB"
