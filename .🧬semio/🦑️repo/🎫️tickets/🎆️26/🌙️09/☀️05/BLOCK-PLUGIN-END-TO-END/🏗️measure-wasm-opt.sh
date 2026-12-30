#!/usr/bin/env bash
# 📏️ Peak resident memory of the canonical single-threaded size optimisation of one core: measure-wasm-opt.sh <core.wasm> <out.wasm>
OPT=$(ls /Users/ueli/Documents/semio/.cache/b/t/m/binaryen/130/*/bin/wasm-opt | head -1)
s=$(date +%s); BINARYEN_CORES=1 /usr/bin/time -l "$OPT" "$1" -Oz --low-memory-unused --strip-debug --strip-producers --enable-bulk-memory --enable-bulk-memory-opt --enable-call-indirect-overlong --enable-extended-const --enable-multivalue --enable-mutable-globals --enable-nontrapping-float-to-int --enable-reference-types --enable-sign-ext -o "$2" 2>&1 | grep -E 'maximum resident|peak memory|rror'; echo "seconds $(($(date +%s)-s)) in $(stat -f %z "$1") out $(stat -f %z "$2")"
