#!/bin/sh
cd "$(dirname "$0")"
sh native-green-run-2026-11-28.sh clock29 test -p semio-framework-job --lib -- --nocapture clock_stride regressed_clock > 🗑️generated/clock29.out 2>&1
echo "clock done $?" >> 🗑️generated/law29.status
sh native-green-run-2026-11-28.sh dtb29 test -p semio-s-artifact-draw-drawing-editor-tests --lib -- --nocapture demo_then_blank_example_load > 🗑️generated/dtb29.out 2>&1
echo "dtb done $?" >> 🗑️generated/law29.status
