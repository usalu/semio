#!/bin/sh
# 📏️ Walk against tree index at 200, 1,000 and 5,000 made-up folders; run from the checkout (or copy) that holds turn 19. The run itself stays under one minute; the build before it is not counted.
set -eu
export RUSTUP_AUTO_INSTALL=0 CARGO_NET_OFFLINE=true
CARGO="${CARGO:-cargo}"
"$CARGO" test --offline --release -p semio-framework-repo-codebase --lib --no-run
"$CARGO" test --offline --release -p semio-framework-repo-codebase --lib walk_against_index -- --ignored --nocapture
