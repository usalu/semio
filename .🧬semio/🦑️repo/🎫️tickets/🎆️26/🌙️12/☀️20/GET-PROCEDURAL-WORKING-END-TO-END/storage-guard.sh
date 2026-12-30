#!/bin/bash
# 🛟️ Frees what a component pass of this ticket's build no longer reads: the intermediates once its compiler provenance is sealed, the whole lane once the pass has finished. Reads only the log of the running attempt.
log="$1"; lanes=/Users/ueli/.l/3f08/x/p-16c1dec9/m/u/l; done_marks=" "
idle() { ! ps -axEo command | grep -v grep | grep -E '(^|/)(cargo|rustc)( |$)' | grep -q "$lanes/$1" && ! lsof -Fn 2>/dev/null | grep -q "$lanes/$1/$2"; }
free() { df -m "$lanes" | awk 'NR==2{print $4}'; }
while sleep 5; do
  [ -f "$log" ] || continue
  started=$(stat -f %B "$log")
  while IFS=' ' read -r line kind lane; do
    mark="$started:$line"
    case "$done_marks" in *" $mark "*) continue;; esac
    [[ "$lane" =~ ^p[0-9a-f]{6}$ ]] && [ -d "$lanes/$lane" ] || continue
    if [ "$kind" = sealed ] && idle "$lane" wasm32-wasip2/prototype/build; then
      for unit in "$lanes/$lane"/wasm32-wasip2/prototype/build/*/; do
        [ -n "$(find "$unit" -name '*.wasm' -print -quit)" ] || rm -rf "$unit"
      done
      done_marks="$done_marks$mark "; echo "GUARD freed intermediates of $lane, $(free) MiB free"
    elif [ "$kind" = finished ] && idle "$lane" ""; then
      rm -rf "${lanes:?}/$lane"; done_marks="$done_marks$mark "; echo "GUARD freed finished lane $lane, $(free) MiB free"
    fi
  done < <(awk '/^CARGO_BUILD_BUILD_DIR=/{n=split($0,p,"/");lane=p[n]} /^\[native-build\] compiler provenance sealed/{print NR,"sealed",lane} /^\[native-build\] [1-9][0-9]* unit\(s\), .* 0 failure\(s\) in/{print NR,"finished",lane}' "$log")
done
