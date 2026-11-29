#!/usr/bin/env bash
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"
until [ -f "$G/lguest3-build4.log" ] && grep -q '^exit=' "$G/lguest3-build4.log"; do sleep 10; done
B=$(ls -t "$G"/lclose-native/b/debug/build/semio-plugin-guest-contract/*/out/semio_plugin_guest_contract-* | grep -v '\.d$\|rmeta' | head -1)
cp "$B" "$G/lguest3-bin-b4"; export RUST_MIN_STACK=134217728
out="$G/lguest3-runs4.txt"; : > "$out"; echo "binary $(ls -la --time-style=full-iso "$G/lguest3-bin-b4" | cut -c25-)" >> "$out"
for t in 1 4 default; do for i in 1 2 3; do
 if [ $t = default ]; then timeout 300 "$G/lguest3-bin-b4" > "$G/r4-$t-$i.txt" 2>&1; else timeout 300 "$G/lguest3-bin-b4" --test-threads=$t > "$G/r4-$t-$i.txt" 2>&1; fi
 echo "threads=$t run=$i rc=$? $(grep 'test result' "$G/r4-$t-$i.txt" | cut -c1-70) failed: $(grep -E '^test .*FAILED' "$G/r4-$t-$i.txt" | sed 's/.*:://;s/ \.\.\..*//' | tr '\n' ' ')" >> "$out"
done; done
echo done >> "$out"
