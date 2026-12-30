#!/bin/bash
# Copies the listed files that are too large for the connection between the machines, compressed and in pieces below 900 KB, into a folder beside this script.
# Changes and deletes nothing else. Start: bash copy-large.sh
set -u
here="$(cd "$(dirname "$0")" && pwd)"; root="${1:-$HOME/Documents/semio}"; out="$here/large-pieces/$(hostname -s)"
cd "$root" || exit 1
mkdir -p "$out" && : > "$out/list.txt"; count=0
copy() {
  [ -f "$1" ] || return 0
  local name; name="$(printf %s "$1" | shasum -a 256 | cut -c1-16)"
  gzip -c "$1" | split -b 900000 - "$out/$name."
  printf '%s  %s\n' "$(shasum -a 256 < "$1" | cut -c1-64)" "$1" >> "$out/list.txt"; count=$((count + 1))
}
while IFS= read -r file; do [ -n "$file" ] && copy "$file"; done <<'FILES'
🖼️figures/🏛️old-architecture/🦗️nakagin-capsule-tower.gh
🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/used-chain-post-fence/🔣️.json
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/COMPLETE-USED-AND-RECLAIMED-STAFFAGE-COLLECTIONS/assets/used-chain-post-fence/🔣️.json
🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🪑️objects/used-sousaphone/🔣️.json
🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🪑️objects/used-clothes-airer/🎭️styles/aquarell/🔣️.json
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/COMPLETE-USED-AND-RECLAIMED-STAFFAGE-COLLECTIONS/assets/used-sousaphone/🔣️.json
🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/used-chain-post-fence/🎭️styles/aquarell/🔣️.json
🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/used-stainless-flue-sections/🔣️.json
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/COMPLETE-USED-AND-RECLAIMED-STAFFAGE-COLLECTIONS/assets/used-stainless-flue-sections/🔣️.json
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/COMPLETE-USED-AND-RECLAIMED-STAFFAGE-COLLECTIONS/assets/used-french-horn/🔣️.json
🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🪑️objects/used-music-stands-and-chairs/🎭️styles/aquarell/🔣️.json
🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/used-stainless-flue-sections/🎭️styles/manga/🔣️.json
🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/used-stainless-flue-sections/🎭️styles/goofy/🔣️.json
🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/used-air-handling-unit/🎭️styles/goofy/🔣️.json
🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🪑️objects/used-instrument-flight-cases/🎭️styles/aquarell/🔣️.json
🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔌️appliances/used-turntable-dj-setup/🎭️styles/aquarell/🔣️.json
🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🪑️objects/used-balcony-furniture-set/🎭️styles/aquarell/🔣️.json
🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔌️appliances/used-mixing-console/🎭️styles/aquarell/🔣️.json
🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🪑️objects/used-trombone/🎭️styles/aquarell/🔣️.json
🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/used-spiral-duct-bundle/🔣️.json
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/COMPLETE-USED-AND-RECLAIMED-STAFFAGE-COLLECTIONS/assets/reclaimed-window-shutters/🔣️.json
🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/used-pergola/🔣️.json
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/COMPLETE-USED-AND-RECLAIMED-STAFFAGE-COLLECTIONS/assets/used-spiral-duct-bundle/🔣️.json
🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/reclaimed-window-shutters/🔣️.json
🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/used-spiral-duct-bundle/🎭️styles/goofy/🔣️.json
🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/used-spiral-duct-bundle/🎭️styles/aquarell/🔣️.json
🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/used-spiral-duct-bundle/🎭️styles/retro/🔣️.json
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/gc-eviction/dedupe-help-places/change.patch
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/native-execution/10-default-semio.patch
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/native-execution/9b-remove-nx.patch
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/one-catalogue/turn10.patch
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/outcome-packages/P12.patch
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/outcome-packages/P13.patch
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/outcome-packages/after/first-look.patch
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/outcome-packages/after/second-look.patch
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/outcome-packages/after/typescript-leftovers.patch
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/outcome-packages/red-tests/5-profile-vectors.patch
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/outcome-packages/turns/turn10.patch
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/resident-promises/land-batch-exits.patch
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/sync-chain/30-slice-2.patch
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/sync-chain/drafts/root-gate-law-ts.patch.wrong-base-do-not-apply
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/COMPLETE-USED-AND-RECLAIMED-STAFFAGE-COLLECTIONS/assets/used-pergola/🔣️.json
🌎️hub/🧩️compositions/📕️norm/🧩️extensions/⛰️eurocode-ground/🧩️component/🔣️.json
🌎️hub/🧩️compositions/📕️norm/🧩️extensions/📇️product-data/🧩️component/🔣️.json
🌎️hub/🧩️compositions/📕️norm/🧩️extensions/📒️energy/🧩️component/🔣️.json
🌎️hub/🧩️compositions/📕️norm/🧩️extensions/📓️eurocode-structural/🧩️component/🔣️.json
🌎️hub/🧩️compositions/📕️norm/🧩️extensions/📗️eurocode/🧩️component/🔣️.json
🌎️hub/🧩️compositions/📕️norm/🧩️extensions/📙️eurocode-materials/🧩️component/🔣️.json
✏️s/🔌️plugins/📕️norm/🧪️tests/🧫️fixtures/📇️mutation-leaf-taxonomy-v2/🔣️.json
✏️s/🔌️plugins/📕️norm/🧪️tests/🧫️fixtures/📇️mutation-leaf-taxonomy-v1/🔣️.json
✏️s/🔌️plugins/📕️norm/⚖️compliance/📜️annex-and-tables/🔖️ndp/🔣️.json
✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧩️en1994/🏅️standards/🔖️1/🪆️subsets/✳️any/🎬️scene/🧪️tests/🧫️fixtures/🎪️showcase/🔣️.json
✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧹️clear-zone-hourly-comfort/✅apply/🔣️.before.json
✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🗓️change-zone-hourly-comfort/✅apply/🔣️.after.json
✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🗓️change-zone-hourly-comfort/✅apply/🔣️.diff.json
FILES
while IFS= read -r file; do copy "${file#./}"; done < <(find . -path ./.git -prune -o -path ./node_modules -prune -o -name 'NotoSansCJKsc-Subset.otf' -size +1000k -print 2>/dev/null | head -3)
echo; echo "Ready: $count files copied to $out / Fertig: $count Dateien kopiert nach $out"
