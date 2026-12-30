#!/bin/sh
# 🚨️ emergency-supervised.sh <checksum>: one supervised run on the text of `mesh-41-CHECK-ONLY-stage`; the machine's mesh service, snapshots and mounted images are written down before and after.
T="$HOME/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS"; X="$HOME/.local/share/semio/mesh-41-CHECK-ONLY-stage"; W="$HOME/.local/share/semio/trial-59-41/rustbox"; G="$T/🗑️generated"
sum() { python3 -I "$T/mesh-text-sum.py" "$X"; }
[ "$(sum)" = "$1" ] || { echo "the text is not the one agreed: $(sum)"; exit 8; }
facts() { echo "mesh $(pgrep -f 'fleet/mesh/mesh.mjs serve' | sort | tr '\n' ' ')"; for p in $(pgrep -f 'fleet/mesh/mesh.mjs serve'); do ps -o lstart= -p "$p"; done; /usr/bin/tmutil listlocalsnapshots / ; /usr/bin/hdiutil info | grep -E '^image-path|^/dev/.*/' | sort; }
facts > "$G/emergency-before.txt"; mesh=$(pgrep -f 'fleet/mesh/mesh.mjs serve' | head -1); [ -n "$mesh" ] || { echo "no mesh service found"; exit 8; }
python3 -I "$T/trial-59-41/trial-mirror.py" "$X" "$W/mirror" || exit 8
TRIAL_BOX=rustbox TRIAL_LIMIT=300 "$T/trial-59-41/box.sh" /bin/zsh "$T/emergency-supervised-inner.sh" "$T" "$HOME" "$mesh"; code=$?
facts > "$G/emergency-after.txt"; echo "[check] run: exit $code"; if diff "$G/emergency-before.txt" "$G/emergency-after.txt"; then echo "[check] machine unchanged"; else echo "[check] machine CHANGED, see above"; fi
[ "$(sum)" = "$1" ] && echo "[check] text unchanged" || echo "[check] text CHANGED during the run"
