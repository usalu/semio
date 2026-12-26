#!/usr/bin/env bash
# usage: relink.sh <clone>   points every absolute link of a cloned source tree that leads into another ~/.sb* tree at the clone itself, then proves it
t=$(cd "$1" && pwd) || exit 1; n=0
while IFS= read -r l; do a=$(readlink "$l"); case "$a" in "$t"/*) ;; "$HOME"/.sb*/*) r=${a#"$HOME"/.sb*/}; r=${r#*/}; ln -sfn "$t/$r" "$l"; n=$((n+1));; esac; done < <(find "$t" -maxdepth 14 -type l 2>/dev/null)
echo "relinked $n in $t"
left=$(find "$t" -maxdepth 14 -type l 2>/dev/null | while IFS= read -r l; do readlink "$l"; done | grep -E "^$HOME/\.sb" | grep -vcF "$t/"); echo "still pointing at another tree: $left"; [ "$left" = 0 ]
