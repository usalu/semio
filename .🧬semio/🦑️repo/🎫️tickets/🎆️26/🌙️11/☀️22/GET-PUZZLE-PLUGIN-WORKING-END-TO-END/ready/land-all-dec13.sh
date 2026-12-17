#!/usr/bin/env bash
# 🛬️ Joint landing of dec13: usage `land-all-dec13.sh check [N...]` (every base, nothing saved), `save N` (one step: bases first, then one save per file), `verify N` (the commands that prove step N). Steps: 1 shared selection-index crate, 2 3D engine files, 3 3D mount and test moves, 4 diagnostic parts 9 (ready/diag-parts9), 5 2D engine (ready/m2d13-final, its base.md5 list), 6 2D mount (pending), 7 cleanup (ready/cleanup-dec13, last). FINAL3D overrides the 3D engine source directory.
set -u
here=$(cd "$(dirname "$0")" && pwd); root=${LAND_ROOT:-$(git -C "$here" rev-parse --show-toplevel)}; ticket=$here/..
FINAL3D=${FINAL3D:-$here/m3d13-final2}
A3=$root/✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d; M3=$A3/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations; IO3=$A3/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/🧬️mutations
E3=$here/engine-crates/3d
DG=$root/🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/⚠️diagnostic; D9=$here/diag-parts9
D2=$root/✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧳️retained; F2=$here/m2d13-final; CL=$here/cleanup-dec13
PZ=${A3#$root/}; PZ=${PZ%/🗿️artifacts/🧊️3d}; LOCKS3=("$PZ/🏭️bridge" "$PZ/🗿️artifacts/◻️2d" "$PZ/🗿️artifacts/🖐️5d" "$PZ/🗿️artifacts/🧊️3d" "✏️s/🧑‍💻dev/🧹️fixture-sweep" "🌎️hub")
A2=$root/✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d; S2=$A2/🏅️standards/🔖️1/🪆️subsets/✳️any; RC2=$S2/🧬️schema/📸️snapshot/🧪️tests/🧬️retained-clone; PK2=$RC2/📦️packages/🦀️rust; K2=$here/engine-crates/2d
ED3=$A3/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor; MT=$here/mount-3d
RP=$root/🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/📦️packages/🦀️rust/Cargo.toml
fin(){ grep -aq '^exit 0' "$1" || grep -aq '^ *Finished ' "$1"; }
step_pairs(){
  case $1 in
  2) (cd "$FINAL3D" && find . -type f | sort) | while read -r f; do echo "$FINAL3D/${f#./}|$M3/🧳️retained/${f#./}"; done ;;
  3) echo "$E3/🦀️.rs.new|$M3/🦀️.rs"; echo "$E3/Cargo.toml.new|$M3/📦️packages/🦀️rust/Cargo.toml"; echo "$E3/unit.🦀️.rs.new|$M3/🧪️tests/🔬️unit/🦀️.rs"; echo "$E3/committed-fixtures.🦀️.rs.new|$M3/🧪️tests/🔬️committed-fixtures/🦀️.rs"; echo "$E3/wire-format-guard.🦀️.rs.new|$IO3/🧪️tests/🔬️wire-format-guard/🦀️.rs"; echo "$E3/io-binary.🦀️.rs.new|$IO3/🦀️.rs" ;;
  6) echo "$K2/mirror.🦀️.rs.new|$PK2/🪞️mirror/🦀️.rs"; echo "$K2/retained-clone.🦀️.rs.new|$RC2/🦀️.rs"; echo "$K2/wire-format-guard.🦀️.rs.new|$S2/🚪️io/💾️binary/🧬️mutations/🧪️tests/🔬️wire-format-guard/🦀️.rs"; echo "$K2/io-binary.🦀️.rs.new|$S2/🚪️io/💾️binary/🧬️mutations/🦀️.rs"; echo "$K2/unit.🦀️.rs.new|$S2/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs"; echo "$K2/enum.🦀️.rs.new|$S2/🧬️schema/🧬️mutations/🦀️.rs"; echo "$K2/Cargo.toml.new|$PK2/Cargo.toml" ;;
  3b) echo "$MT/emission-test.rs|$ED3/🧪️tests/🔬️original-emission/🦀️.rs"; echo "$MT/emission-test.json|$ED3/🧪️tests/🔬️original-emission/🔣️.json"; echo "$MT/editor-Cargo.toml.new|$ED3/📦️packages/🦀️rust/Cargo.toml"; echo "$MT/play-snapshot-authority-and-codecs-🦀️.rs.new|$ED3/📸️snapshot/🌱️play-snapshot-authority-and-codecs/🦀️.rs" ;;
  5) while read -r base file rest; do [ -z "${rest:-}" ] && echo "$F2/$file|$D2/$file"; done < "$F2/base.md5" ;;
  7) echo "$CL/list-editor-tests.rs|$root/🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🪜️list-editor/🧪️tests/🦀️.rs" ;;
  4) echo "$D9/diagnostic.new.rs|$DG/🦀️.rs"; echo "$D9/details-tests.new.rs|$DG/🧪️tests/🪧️details/🦀️.rs"; echo "$D9/details-fixture.json|$DG/🧪️tests/🪧️details/🧫️fixtures/🔣️.json" ;;
  esac
}
base_of(){ local n=$(basename "$1"); local f=$(dirname "$1")/$n.base.md5; [ -f "$f" ] && cut -c1-32 "$f"; }
scan_step(){
  local files bad=0; case $1 in 1) files=$(find "$here/engine-crates/selection-index" -type f) ;; 2|3|3b|4|5|6|7) files=$(step_pairs "$1" | cut -d'|' -f1) ;; *) return 0 ;; esac
  while read -r f; do [ -f "$f" ] || continue; if grep -aqF -e "/home/deck" -e "🎫️tickets" -e "🗑️generated" "$f"; then echo "REFUSED absolute or ticket path in $f"; bad=1; fi; done <<< "$files"
  return $bad
}
check_step(){
  scan_step "$1" || return 1
  case $1 in
  1) "$here/land-all/step1-selection-index.sh" check; return $? ;;
  2) local ok=0; while read -r tag m d; do [ "$tag" = OBSOLETE ] || continue; if [ -e "$d" ] && [ "$(md5sum "$d" | cut -c1-32)" != "$m" ]; then echo "BASE MISMATCH (obsolete file changed) $d"; ok=1; fi; done < "$here/land-all/step2.bases"
     while IFS='|' read -r s d; do if [ -e "$d" ]; then
        if [ "$(md5sum "$d" | cut -c1-32)" != "$(grep -F " $d" "$here/land-all/step2.bases" 2>/dev/null | grep -v '^OBSOLETE' | cut -c1-32)" ]; then echo "BASE MISMATCH $d"; ok=1; fi
     else grep -qF "ABSENT $d" "$here/land-all/step2.bases" 2>/dev/null || { echo "BASE MISMATCH (appeared) $d"; ok=1; }; fi; done < <(step_pairs 2); return $ok ;;
  3b) local ok=0; while IFS='|' read -r s d; do b=$(grep -F " $d" "$MT/base.md5" | cut -c1-32); if [ -n "$b" ]; then [ "$(md5sum "$d" | cut -c1-32)" = "$b" ] || { echo "BASE MISMATCH $d"; ok=1; }; else [ ! -e "$d" ] || { echo "BASE MISMATCH (present) $d"; ok=1; }; fi; done < <(step_pairs 3b); return $ok ;;
  6) local ok=0; while IFS='|' read -r s d; do b=$(base_of "$s"); [ "$(md5sum "$d" | cut -c1-32)" = "$b" ] || { echo "BASE MISMATCH $d"; ok=1; }; done < <(step_pairs 6); return $ok ;;
  3|4) local ok=0; while IFS='|' read -r s d; do b=$(base_of "$s"); [ "$(md5sum "$d" | cut -c1-32)" = "$b" ] || { echo "BASE MISMATCH $d"; ok=1; }; done < <(step_pairs "$1"); return $ok ;;
  5) local ok=0; while read -r base file rest; do d=$D2/$file; if [ "$base" = absent ]; then [ ! -e "$d" ] || { echo "BASE MISMATCH (present) $d"; ok=1; }; else [ "$(md5sum "$d" 2>/dev/null | cut -c1-32)" = "$base" ] || { echo "BASE MISMATCH $d"; ok=1; }; fi; done < "$F2/base.md5"; return $ok ;;
  7) local ok=0; while read -r md5 path; do [ "$(md5sum "$path" | cut -c1-32)" = "$md5" ] || { echo "BASE MISMATCH $path"; ok=1; }; done < "$CL/land-cleanup.bases"; return $ok ;;
  esac
}
locks_of(){ case $1 in 3|3b) printf '%s\n' "${LOCKS3[@]}" ;; 6) echo "${A2#$root/}" ;; esac; }
case ${1:-} in
  record2) : > "$here/land-all/step2.bases"; (cd "$M3/🧳️retained" 2>/dev/null && find . -type f | while read -r f; do [ -e "$FINAL3D/${f#./}" ] || echo "OBSOLETE $(md5sum "$f" | cut -c1-32) $M3/🧳️retained/${f#./}"; done) >> "$here/land-all/step2.bases"; while IFS='|' read -r s d; do if [ -e "$d" ]; then echo "$(md5sum "$d" | cut -c1-32) $d" >> "$here/land-all/step2.bases"; else echo "ABSENT $d" >> "$here/land-all/step2.bases"; fi; done < <(step_pairs 2) ;;
  check) shift; rc=0; for n in ${@:-1 2 3}; do check_step "$n" || rc=1; done; [ $rc = 0 ] && echo "all bases ok"; exit $rc ;;
  save) n=$2; check_step "$n" || { echo "not saving step $n"; exit 1; }
     bk=$ticket/🗑️generated/land-all-backup/step$n; rm -rf "$bk"; mkdir -p "$bk"
     if [ "$n" = 1 ]; then : > "$bk/created.list"; else while IFS='|' read -r s d; do if [ -e "$d" ]; then mkdir -p "$bk/old/$(dirname "${d#$root/}")"; cp -p "$d" "$bk/old/${d#$root/}"; else echo "$d" >> "$bk/created.list"; fi; done < <(step_pairs "$n"); fi
     if [ "$n" = 5 ]; then while read -r base file rest; do [ -n "${rest:-}" ] && [ -e "$D2/$file" ] && { mkdir -p "$bk/old/$(dirname "${D2#$root/}/$file")"; cp -p "$D2/$file" "$bk/old/${D2#$root/}/$file"; }; done < "$F2/base.md5"; fi
     if [ "$n" = 2 ]; then grep '^OBSOLETE' "$here/land-all/step2.bases" | while read -r tag m d; do [ -e "$d" ] && { mkdir -p "$bk/old/$(dirname "${d#$root/}")"; cp -p "$d" "$bk/old/${d#$root/}"; }; done; fi
     while read -r l; do [ -n "$l" ] && { mkdir -p "$bk/locks/$l"; cp -p "$root/$l/Cargo.lock" "$bk/locks/$l/Cargo.lock"; }; done < <(locks_of "$n")
     if [ "$n" = 1 ]; then "$here/land-all/step1-selection-index.sh" save; else while IFS='|' read -r s d; do mkdir -p "$(dirname "$d")"; cp "$s" "$d" || { echo "SAVE FAILED $d; restore with: $0 restore $n"; exit 1; }; echo "$(md5sum "$s" | cut -c1-32) $d" >> "$bk/saved.list"; done < <(step_pairs "$n"); fi
     if [ "$n" = 2 ]; then grep '^OBSOLETE' "$here/land-all/step2.bases" | while read -r tag m d; do [ -e "$d" ] && [ "$(md5sum "$d" | cut -c1-32)" = "$m" ] && { echo "removing obsolete $d"; rm "$d"; }; done; fi
     if [ "$n" = 5 ]; then while read -r base file rest; do [ -n "${rest:-}" ] && [ -e "$D2/$file" ] && [ "$(md5sum "$D2/$file" | cut -c1-32)" = "$base" ] && { echo "removing $file"; rm "$D2/$file"; }; done < "$F2/base.md5"; rmdir "$D2/🧮️engine" "$D2/🟢️node" 2>/dev/null || true; fi
     echo "step $n saved; previous contents in $bk (restore with: $0 restore $n)"
     if [ "$n" = 3 ] || [ "$n" = 3b ]; then "$ticket/crate-split-locks.sh" "${LOCKS3[@]}" || { echo "LOCK REFRESH FAILED; restore with: $0 restore $n"; exit 1; }; fi
     if [ "$n" = 3b ] && [ "${NOVERIFY:-0}" != 1 ]; then
       lg=$ticket/🗑️generated; "$ticket/eng13-test-ret.sh" "$lg/land3b-emission.log" 2000 --manifest-path "$ED3/📦️packages/🦀️rust/Cargo.toml" --test editor-original-emission; grep -aq '^exit 0' "$lg/land3b-emission.log" || { echo "3b CHECK FAILED (fix in place, step 3 stays): $lg/land3b-emission.log"; exit 1; }
       echo "step 3b checks passed"
     fi
     if [ "$n" = 3 ] && [ "${NOVERIFY:-0}" != 1 ]; then
       mf="$M3/📦️packages/🦀️rust/Cargo.toml"; lg=$ticket/🗑️generated
       "$ticket/crate-split-check-ret.sh" "$lg/land3-lib.log" 2000 --manifest-path "$mf" --lib; fin "$lg/land3-lib.log" || { echo "CHECK FAILED --lib: $lg/land3-lib.log; restore with: $0 restore 3"; exit 1; }
       "$ticket/crate-split-check-ret.sh" "$lg/land3-tests.log" 2000 --manifest-path "$mf" --tests --features testing; fin "$lg/land3-tests.log" || { echo "CHECK FAILED --tests: $lg/land3-tests.log; restore with: $0 restore 3"; exit 1; }
       echo "step 3 checks passed"
     fi
     if [ "$n" = 6 ]; then "$ticket/crate-split-locks.sh" "${A2#$root/}" || { echo "LOCK REFRESH FAILED; restore with: $0 restore 6"; exit 1; }; fi
     if [ "$n" = 6 ] && [ "${NOVERIFY:-0}" != 1 ]; then
       mf="$PK2/Cargo.toml"; lg=$ticket/🗑️generated
       "$ticket/crate-split-check-ret.sh" "$lg/land6-lib.log" 2000 --manifest-path "$mf" --lib; fin "$lg/land6-lib.log" || { echo "CHECK FAILED --lib: $lg/land6-lib.log; restore with: $0 restore 6"; exit 1; }
       "$ticket/crate-split-check-ret.sh" "$lg/land6-tests.log" 2000 --manifest-path "$mf" --tests --features testkit; fin "$lg/land6-tests.log" || { echo "CHECK FAILED --tests: $lg/land6-tests.log; restore with: $0 restore 6"; exit 1; }
       echo "step 6 checks passed"
     fi
     if [ "$n" = 4 ] && [ "${NOVERIFY:-0}" != 1 ]; then
       lg=$ticket/🗑️generated; for spec in "--lib:38" "--test original-diagnostic:23" "--test original-work-grant:5" "--test same-source-receiving:7"; do
         tgt=${spec%:*}; want=${spec##*:}; nm=$(echo "$tgt" | tr -d ' -'); "$ticket/eng13-test-ret.sh" "$lg/land4-$nm.log" 2000 --manifest-path "$RP" $tgt
         grep -aq '^exit 0' "$lg/land4-$nm.log" && grep -aq "test result: ok. $want passed" "$lg/land4-$nm.log" || { echo "CHECK FAILED $tgt (expected $want passed): $lg/land4-$nm.log; restore with: $0 restore 4"; exit 1; }
       done; echo "step 4 checks passed"
     fi ;;
  restore) n=$2; bk=$ticket/🗑️generated/land-all-backup/step$n; [ -d "$bk" ] || { echo "no backup for step $n"; exit 1; }
     clash=0; [ -f "$bk/saved.list" ] && while read -r m d; do [ -e "$d" ] && [ "$(md5sum "$d" | cut -c1-32)" != "$m" ] && ! { [ -e "$bk/old/${d#$root/}" ] && cmp -s "$d" "$bk/old/${d#$root/}"; } && { echo "CHANGED SINCE SAVE $d"; clash=1; }; done < "$bk/saved.list"
     [ $clash = 0 ] || [ "${FORCE:-0}" = 1 ] || { echo "not restoring step $n: merge the files above by hand"; exit 1; }
     [ -d "$bk/locks" ] && (cd "$bk/locks" && find . -name Cargo.lock | while read -r f; do cp -p "$f" "$root/${f#./}"; done)
     [ -d "$bk/old" ] && { (cd "$bk/old" && find . -type f | while read -r f; do mkdir -p "$root/$(dirname "${f#./}")" && cp -p "$f" "$root/${f#./}" || echo "NOT RESTORED ${f#./}"; done) | grep . && exit 1; }
     [ -f "$bk/created.list" ] && while read -r f; do [ -n "$f" ] && rm -f "$f"; done < "$bk/created.list"
     [ "$n" = 1 ] && echo "step 1: remove the new crate directory and the two inserted lines (member, build owner) by hand or via git diff"
     echo "step $n restored" ;;
  verify) n=$2; lib=$ticket/crate-split-check-ret.sh
     case $n in
     1) echo "$ticket/crate-split-locks.sh 🧰️framework"; echo "repo capacity run --memory=2000 -- cargo test --offline -p semio-framework-replication-retained-selection-index --manifest-path 🧰️framework/Cargo.toml" ;;
     2) echo "nothing mounted yet: no check (engine files are unreferenced until step 3)" ;;
     4) echo "retained package, 2000 MB, four targets: --lib (38), original-diagnostic (23), original-work-grant (5), same-source-receiving (7); runs automatically after save 4" ;;
     5|6) echo "$ticket/crate-split-locks.sh ${A2#$root/}"; echo "cargo check --manifest-path $PK2/Cargo.toml --lib   |   --tests --features testkit   |   repo limits ✏️s/🔌️plugins/🧩️puzzle --strict --language=en  (step 5 needs step 4 first: the 9-part far drift text)" ;;
     3b) echo "$ticket/crate-split-locks.sh ${LOCKS3[*]}"; echo "$ticket/eng13-test-ret.sh <log> 2000 --manifest-path $ED3/📦️packages/🦀️rust/Cargo.toml --test editor-original-emission" ;;
     3) echo "$ticket/crate-split-locks.sh ${LOCKS3[*]}   (all six workspace locks that contain the 3D mutations crate; save 3 runs it before the checks)"; M="--manifest-path $M3/📦️packages/🦀️rust/Cargo.toml"; echo "cargo check $M --lib   |   cargo check $M --tests --features testing   |   repo limits ✏️s/🔌️plugins/🧩️puzzle --strict --language=en" ;;
     esac ;;
  *) echo "usage: $0 record2|check [N...]|save N|restore N|verify N"; exit 1 ;;
esac
