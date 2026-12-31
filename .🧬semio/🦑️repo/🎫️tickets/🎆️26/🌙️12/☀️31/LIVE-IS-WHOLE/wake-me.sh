#!/bin/sh
# 🔔️ Ends with a line as soon as something needs me: a crate named on live is missing for more than 45 seconds, or the hub's list names en1997 or en1998 below 📗️eurocode again, whatever its sum. With a path as argument also when that path appears. A few light reads a minute. Usage, from the checkout root: sh wake-me.sh [path]
D="$(dirname "$0")"; e=$(($(date +%s)+3400)); while [ $(date +%s) -lt $e ]; do
[ -n "$1" ] && [ -e "$1" ] && { echo "$(date +%T) IT IS THERE: $1"; exit 0; }
grep -qE '📗️eurocode/🗃️apps/(🌍️en1997|🫨️en1998)' 🌎️hub/Cargo.toml && { echo "$(date +%T) THE OLD LINES ARE BACK IN THE HUB LIST ($(shasum -a 256 🌎️hub/Cargo.toml | cut -c1-8))"; exit 0; }
a="$(nice python3 -I "$D/absent-paths.py")"; case "$a" in *", 0 absent") ;; *) sleep 45; a="$(nice python3 -I "$D/absent-paths.py")"; case "$a" in *", 0 absent") ;; *) [ "$a" = "$(cat "$D/🗑️generated/absent-known.txt" 2>/dev/null)" ] || { echo "$(date +%T) CRATES MISSING"; echo "$a" | cut -c1-260; echo "$a" > "$D/🗑️generated/absent-known.txt"; exit 0; };; esac;; esac
sleep 40; done; echo "$(date +%T) nothing in this hour"
