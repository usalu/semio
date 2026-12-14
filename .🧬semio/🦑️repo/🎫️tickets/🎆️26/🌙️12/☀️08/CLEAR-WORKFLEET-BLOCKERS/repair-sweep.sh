#!/bin/zsh
# 🧹️ Checks all crates of the open REPAIR tickets with their tests, one cargo run per workspace; reruns a workspace only for admission waits: repair-sweep.sh <ticket folder> [first w index].
setopt NO_BG_NICE
cd /Users/ueli/Documents/semio || exit 2
ticket="$1"; out="$ticket/🗑️generated/sweep"; mkdir -p "$out"; export SEMIO_LANGUAGE=en
index=0
cut -f3 "$ticket/🗑️generated/rpa/crates.tsv" | /usr/bin/grep 'Cargo.toml$' | sort | uniq -c | sort -rn | sed -E 's/^ *[0-9]+ //' | while IFS= read -r manifest; do
  index=$((index+1)); [ $index -lt ${2:-1} ] && continue; packages=()
  awk -F'\t' -v m="$manifest" '$3==m{print $2}' "$ticket/🗑️generated/rpa/crates.tsv" | sort -u | while IFS= read -r name; do packages+=(-p "$name"); done
  for round in 1 2 3; do
    log="$out/w$index-r$round.txt"
    echo "START w$index r$round $(date +%H:%M:%S) $((${#packages}/2)) crates $manifest" >> "$out/status"
    repo cargo --store=shared --configuration=prototype -- check --manifest-path "$manifest" --tests --keep-going "${packages[@]}" > "$log" 2>&1 < /dev/null; rc=$?
    echo "END w$index r$round rc=$rc $(date +%H:%M:%S)" >> "$out/status"
    [ $rc -eq 0 ] && break
    /usr/bin/grep -q 'admission-tempfail' "$log" || break
  done
done
echo "DONE $(date +%H:%M:%S)" >> "$out/status"
