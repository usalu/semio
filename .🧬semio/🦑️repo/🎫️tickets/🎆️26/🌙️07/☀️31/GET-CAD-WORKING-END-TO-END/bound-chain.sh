#!/bin/sh
# 📏️ After link-chain.sh: peak of every rustc crate unit while building each of the six over-ceiling crates ONCE through rust-native.sh (rustc-bound: one compiler thread), one admitted cargo at a time. Sampler: resident MB per `--crate-name` over the process tree, written to generated/bound-<crate>.txt (largest first).
T=/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END
G="$T/🗑️generated"
S=/Users/ueli/Documents/semio
run() { crate=$1; dir=$2
  marker=$(mktemp -u); : > "$marker"
  ( while [ -e "$marker" ]; do ps -axo rss=,command= | grep -- "--crate-name" | grep -v grep | awk '{r=$1; for(i=2;i<=NF;i++) if($i=="--crate-name"){n=$(i+1); t=0; for(j=2;j<=NF;j++) if($j=="--test") t=1; print n (t?"[test]":""), r/1024}}' >> "$marker.samples"; sleep 1; done ) &
  sp=$!
  ( cd "$dir" && CAD_ADMIT_LOG=/Users/ueli/t/cad-bin/admit.jsonl sh /Users/ueli/t/cad-bin/rust-native.sh build -p "$crate" > "$G/bound-$crate.log" 2>&1 ); code=$?
  rm -f "$marker"; wait $sp 2>/dev/null
  awk '{if($2>m[$1])m[$1]=$2}END{for(k in m)printf "%s %.0f MB\n",k,m[k]}' "$marker.samples" 2>/dev/null | sort -k2 -n -r > "$G/bound-$crate.txt"; rm -f "$marker.samples"
  echo "$crate exit $code" >> "$G/bound-chain.log"; [ $code -eq 0 ] || [ $code -eq 101 ] || exit $code; }
run semio-hub-cad "$S/🌎️hub/🧩️compositions/📐️cad/📦️packages/🦀️rust"
run semio-plugin-actor-input-decoder "$S/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📥️input/🛬️decoder/📦️packages/🦀️rust"
run semio-plugin-actor-input-wire "$S/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📥️input/📡️wire/📦️packages/🦀️rust"
run semio-os-flow-host-core "$S/🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🧱️flow-host-model/📦️packages/🦀️rust"
