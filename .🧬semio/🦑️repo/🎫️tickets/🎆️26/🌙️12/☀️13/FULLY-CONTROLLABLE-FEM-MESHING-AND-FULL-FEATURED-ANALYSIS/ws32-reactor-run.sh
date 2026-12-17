#!/bin/bash
# usage: ws32-reactor-run.sh <log dir>   runs the reactor crates in lane m7, prunes on low disk
D="$1"; mkdir -p "$D"
S="$(dirname "$0")/ws32-cargo-m7.sh"
B="🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor"
for c in 📦️packages 💼️jobs 🔄️turn 🧬️wit-bridge 🎟️context ⏲️tasks 🏃️runtime/📦️instances 🏃️runtime/🔄️exchange 🏃️runtime/🧰️ops 📥️cold-pair 📨️pending 🩹️patches 🔌️app 🔄️turn/🧯️retirement-drivers-and-turn-limits 🔄️turn/🔌️extension-invocation-and-command-ingress 🔄️turn/🧪️tests/🧿️companion; do

  [ "$c" = "📦️packages" ] && m="$B/📦️packages"
  case "$c" in 🏃️runtime/🧰️ops|🏃️runtime/*|🔄️turn/*) m="$B/$c/📦️packages/🦀️rust/Cargo.toml";; *) m="$B/$c/📦️packages/🦀️rust/Cargo.toml";; esac
  [ "$c" = "📦️packages" ] && m="$B/📦️packages/🦀️rust/Cargo.toml"
  [ "$c" = "🔄️turn/🧪️tests/🧿️companion" ] && m="$B/$c/📦️packages/🦀️rust/Cargo.toml"
  free=$(df -BG /c | awk 'NR==2{gsub("G","",$4);print $4}')
  if [ "$free" -lt 10 ]; then echo "free ${free}G: pruning m7 debug deps before $c" >> "$D/run.log"; rm -rf /c/semio/.cache/t/m7/debug/incremental; fi
  bash "$S" "$D/$(echo "$c" | tr '/' '_').log" "$m" test
  echo "$c: $(tail -1 "$D/$(echo "$c" | tr '/' '_').log") free=$(df -BG /c | awk 'NR==2{print $4}')" >> "$D/run.log"
done
echo done >> "$D/run.log"
