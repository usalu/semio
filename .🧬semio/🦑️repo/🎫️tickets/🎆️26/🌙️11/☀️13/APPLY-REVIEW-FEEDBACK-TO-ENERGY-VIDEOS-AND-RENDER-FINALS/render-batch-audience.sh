#!/usr/bin/env bash
# Usage: PROFILE=final render-batch.sh <language> <audience> <output-root-name> <jobs> <video-id>...   renders the videos one after another with render-audience-mac.sh and keeps going when one fails.
T="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
LANG_="$1"; AUD="$2"; NAME="$3"; JOBS="$4"; shift 4
for video in "$@"; do bash "$T/render-audience-mac.sh" "$LANG_" "$video" "$NAME" "$AUD" "$JOBS"; done
