#!/bin/sh
# 📥️ Lands psd-compression-has-its-manifest-stage once (word of the coordinating session, 31 December, 17:53): only when the file was read from g1-m18 within the last minute and is byte for byte the stage's, live still lacks it, and the hub's lock is the one Cargo accepted with it. Asks up to 15 times. Usage: sh land-psd-once.sh
D="$(cd "$(dirname "$0")" && pwd)"; cd "${D%/.🧬semio/*}" || exit 9; s=psd-compression-has-its-manifest-stage; p="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🗜️compression/📦️packages/🦀️rust/Cargo.toml"; W=45891b658550e1356f7e69f5f68278df702d7aeea470a541a1c70bd7862e37d3; T="$(mktemp -d)"
sha(){ shasum -a 256 "$1" | cut -c1-64; }
[ "$(sha "$HOME/.local/share/semio/$s/tree/$p")" = $W ] || { echo "the stage holds another text"; exit 4; }
i=1; while [ $i -le 15 ]; do
  [ -e "$p" ] && { echo "$(date +%T) live has it already: $(sha "$p" | cut -c1-8)"; exit 0; }
  rm -rf "$T/t"; mkdir "$T/t"; a="$(timeout 100 python3 -I "$D/on-the-machine.py" g1-m18 "$T/t" "$p" 2>&1 | tail -1 | cut -c1-60)"; f="$(find "$T/t" -type f | head -1)"
  if [ -n "$f" ]; then
    [ "$(sha "$f")" = $W ] || { echo "$(date +%T) g1-m18 holds another text now, nothing landed"; exit 4; }
    [ "$(sha 🌎️hub/Cargo.lock | cut -c1-8)" = 1ed7b113 ] || { echo "$(date +%T) the hub's lock has changed since Cargo's answer, nothing landed"; exit 4; }
    echo "$(date +%T) read again, the same"; python3 -I .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE*/apply-stage.py $s --write 2>&1 | tail -4 | cut -c1-300
    [ -e "$p" ] && [ "$(sha "$p")" = $W ] && { echo "$(date +%T) the right file is on live (by whom: see the lines above)"; exit 0; }; echo "$(date +%T) apply-stage.py did not land"; exit 1
  fi
  echo "$(date +%T) try $i: $a"; i=$((i+1)); sleep 20
done; echo "g1-m18 never answered cleanly"; exit 3
