#!/bin/sh
cd /Users/ueli/Documents/semio
HINT=$(printf 'cargo\ncargo:check\ncargo:check:semio-grant-repro2-nonexistent' | shasum -a 256 | cut -c1-32)
H=$HOME/Library/Caches/semio/host-capacity/cargo-units/$HINT.json
printf '{"version":1,"units":772}' > "$H"
repo capacity run --memory=1100 --cpu=1 -- repo cargo --store=shared --configuration=prototype -- check -p semio-grant-repro2-nonexistent > "$1" 2>&1
echo "EXIT=$?" >> "$1"
rm -f "$H"
