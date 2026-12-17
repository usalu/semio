#!/usr/bin/env bash
# 🎭️ Rehearses land-all-dec13.sh on a copy without compiling: every step saved in order, undone in reverse, and one undo refused after a foreign edit. Usage: rehearse-land-all.sh <empty scratch directory>
set -u
here=$(cd "$(dirname "$0")" && pwd); live=$(git -C "$here" rev-parse --show-toplevel); R=$1; rel=${here#$live/}; rt=$R/${rel%/ready}; STEPS="1 2 3 3b 4 5 6 7"
[ -n "$R" ] && [ ! -e "$R" ] || { echo "the scratch directory must not exist yet"; exit 1; }
mkdir -p "$rt/ready"
for d in land-all land-all-dec13.sh diag-parts9 engine-crates mount-3d cleanup-dec13 m3d13-final2 m2d13-final; do cp -rL "$here/$d" "$rt/ready/$d"; done
export LAND_ROOT=$R NOVERIFY=1; L=$rt/ready/land-all-dec13.sh
take(){ [ -e "$live/$1" ] && { mkdir -p "$R/$(dirname "$1")"; cp -p "$live/$1" "$R/$1"; }; return 0; }
source <(sed -n '/^FINAL3D=/,/^base_of/p' "$L" | sed '$d' | sed "1i here=$(printf %q "$rt/ready"); root=$(printf %q "$R")")
for n in $STEPS; do [ $n = 1 ] || step_pairs $n | cut -d'|' -f2 | while read -r d; do take "${d#$R/}"; done; done
grep '^OBSOLETE' "$here/land-all/step2.bases" | cut -d' ' -f3- | while read -r d; do take "${d#$live/}"; done
while read -r base file rest; do take "${D2#$R/}/$file"; done < "$F2/base.md5"
for l in "${LOCKS3[@]}" "🧰️framework"; do take "$l/Cargo.lock"; done; take "🧰️framework/Cargo.toml"; take "📋️build-owners.json"
for f in land-all/step2.bases mount-3d/base.md5 cleanup-dec13/land-cleanup.bases; do sed -i "s#$live/#$R/#g" "$rt/ready/$f"; done
printf '#!/usr/bin/env bash\nfor d in "$@"; do echo "# rehearsal" >> "%s/$d/Cargo.lock"; done\n' "$R" > "$rt/crate-split-locks.sh"; chmod +x "$rt/crate-split-locks.sh"
state(){ (cd "$R" && find . -type f -not -path "./$(dirname "$rel")/*" -print0 | sort -z | xargs -0 md5sum); }
bad=0; state > "$rt/before"; echo "files in the copy: $(wc -l < "$rt/before")"
for n in $STEPS; do state > "$rt/at-$n"; "$L" save $n > "$rt/save-$n.out" 2>&1; rc=$?; echo "save $n: exit $rc, files changed $(state | diff "$rt/at-$n" - | grep -c '^[<>]')"; [ $rc = 0 ] || { bad=1; tail -4 "$rt/save-$n.out"; }
  [ $n = 1 ] || while IFS='|' read -r s d; do cmp -s "$s" "$d" || { echo "  NOT SAVED ${d#$R/}"; bad=1; }; done < <(step_pairs $n); done
"$L" check 1 2 3 3b 4 5 6 7 2>&1 | grep -c MISMATCH | sed 's/^/a second landing is refused, mismatches: /'
victim=$(step_pairs 7 | cut -d'|' -f2 | head -1); cp "$victim" "$rt/victim"; echo "// foreign edit" >> "$victim"; "$L" restore 7 && { echo "  FOREIGN EDIT OVERWRITTEN"; bad=1; }; cp "$rt/victim" "$victim"
for n in 7 6 5 4 3b 3 2; do "$L" restore $n > "$rt/restore-$n.out" 2>&1; rc=$?; state | diff "$rt/at-$n" - > "$rt/diff-$n" && echo "undo $n: exact" || { echo "undo $n: exit $rc, DIFFERENT"; tail -3 "$rt/restore-$n.out"; head -4 "$rt/diff-$n"; bad=1; }; done
echo "rehearsal exit $bad"; exit $bad
