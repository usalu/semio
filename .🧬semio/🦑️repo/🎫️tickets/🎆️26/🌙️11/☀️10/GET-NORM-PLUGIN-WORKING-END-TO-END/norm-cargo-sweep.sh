#!/bin/zsh
# Runs every Norm artifact cargo workspace's tests one after another and records a verdict line per standard.
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END"
G="$T/🗑️generated/cargo-sweep"
mkdir -p "$G"
A="✏️s/🔌️plugins/📕️norm/🗿️artifacts"
for ws in "${@:-⚖️en1990 🏋️en1991 🏛️en1992 🔩️en1993 🧩️en1994 🪵️en1995 🪨️en1996 🌍️en1997 🫨️en1998 🪶️en1999 🧱️din4108 🌬️din16798 ⚡️din18599 📇️iso16757 🏭️vdi3805}"; do
  for w in ${=ws}; do
    name="${w//[^a-z0-9]/}"
    repo cargo --store=shared --configuration=prototype -- test --manifest-path "$A/$w/Cargo.toml" --workspace --no-fail-fast > "$G/$name.txt" 2>&1
    rc=$?
    summary=$(grep -E "^test result:" "$G/$name.txt" | awk '{p+=$4; f+=$6} END {print p" passed, "f" failed"}')
    echo "$(date +%H:%M) $name exit=$rc $summary" | tee -a "$G/summary.txt"
  done
done
