#!/bin/sh
cd /Users/ueli/Documents/semio
HINT=$(printf 'cargo\ncargo:check\ncargo:check:semio-grant-repro-nonexistent' | shasum -a 256 | cut -c1-32)
H=$HOME/Library/Caches/semio/host-capacity/cargo-units/$HINT.json
rm -f "$H"
( for i in $(seq 1 600); do sleep 0.5; [ -f "$H" ] && break; if grep -q "Source snapshot sha256\|Capturing a consistent" "$1" 2>/dev/null; then printf '{"version":1,"units":3000}' > "$H"; break; fi; done ) &
repo cargo --store=shared --configuration=prototype -- check -p semio-grant-repro-nonexistent > "$1" 2>&1
echo "EXIT=$?" >> "$1"
rm -f "$H"
