#!/bin/sh
# ⏱️ Runs a prebuilt store test binary with per-test timing under a capacity grant; usage: binary filter
cd "/Users/ueli/Documents/semio" || exit 1
exec repo capacity run --memory=600 --cpu=1 -- env RUST_MIN_STACK=67108864 SEMIO_LANGUAGE=en "$1" -Zunstable-options --report-time --test-threads=1 "$2"
