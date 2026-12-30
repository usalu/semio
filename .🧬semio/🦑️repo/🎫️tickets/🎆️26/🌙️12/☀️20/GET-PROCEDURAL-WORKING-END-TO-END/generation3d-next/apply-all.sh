#!/bin/sh
# 🩹️ Applies the combined 3D and 2D patch stacks to the repo root: the whole stack on a temporary copy first, then the live tree. Usage: sh <this file> [--check]
set -u
export LC_ALL=C

die() { printf '%s\n' "$*" >&2; exit 1; }

check_only=
case "${1:-}" in '') ;; --check) check_only=1 ;; *) die "usage: sh $0 [--check]" ;; esac

root=$(pwd)
here=$(cd "$(dirname "$0")" && pwd) || die "cannot find the script folder"
other="$here/../generation2d-next"
flow="$here/../flow-extensions-next"
stamp="$here/applied.stamp"
[ -f "$root/Cargo.toml" ] && [ -d "$root/✏️s" ] && [ -d "$root/🧰️framework" ] || die "run from the repo root"

backup=
patch --no-backup-if-mismatch --version >/dev/null 2>&1 && backup=--no-backup-if-mismatch

work=$(mktemp -d "${TMPDIR:-/tmp}/apply-all.XXXXXX") || die "no temporary folder"
trap 'rm -rf "$work"' EXIT
trap 'exit 130' INT TERM
list="$work/list"
: > "$list"

# >>> PATCH LIST: the one place to add a patch, in apply order. "3d:" is this folder, "2d:" ../generation2d-next, "flow:" ../flow-extensions-next, a trailing "?" means only if the file exists.
patches="
3d:00-result-notices
3d:01-step-length-units
3d:02-step-multiple-solids
3d:02b-step-flow-multiple-solids
3d:02c-step-export-compounds
3d:09-decimate-best-mesh
3d:12-face-points
3d:13-doubled-points
3d:15-boolean-contacts-coincident-spheres
3d:15b-whole-spheres
3d:16-split-plane-beside-solid
3d:16b-split-flow-empty-side
3d:02d-step-flow-export-compounds
3d:19-evaluation-adjusted
3d:20-curve-overlaps
3d:22-scaled-axial-extent
3d:23-counts-helix-direction
3d:24-sampling-limits
3d:25-inside-out-volume
3d:10-blends-clamp-full-round
3d:14-blends-shared-corners
3d:26-blends-cavity-zero
3d:04-offset-seamed-supports
3d:07-draft-beside-curved-faces
3d:17-offset-corner-splits-and-collapses
3d:18-offset-rounded-and-self-intersecting
3d:26-offset-cavities-zero
3d:90-wire-kernel
3d:90-wire-flow
3d:90-wire-generation3d
3d:90-wire-export
3d:90-wire-offset
3d:95-review-kernel
3d:95-review-flow
3d:95-review-generation3d
3d:27-retained-sweep-in-plane
3d:28-mesh-weld-default
3d:96-retained-notices
3d:97-one-adjustment-step
3d:97b-retained-kernel-adapter?
3d:97c-stale-tests?
3d:97d-review-retained?
3d:97e-large-solids?
3d:97f-retained-fixes?
3d:98-row-key
2d:01-export-formats-and-styles
2d:02a-draw-merge
2d:02-draw-operators
2d:03-faults-and-wire
2d:07-keyboard-connect
2d:08-localized-names
2d:06-journeys
2d:09-retained-export
3d:99-journeys
3d:99b-sweep-journey
3d:99c-after-2d?
3d:100-general-distance?
3d:101-review-distance?
3d:102-distance-receipts?
3d:110-curve-trim?
3d:111-curve-join?
3d:112-curve-split?
3d:113-curve-extend?
3d:114-review-curves?
3d:115-extend-on-carrier?
3d:120-tangent-chain?
3d:121-corner-setback?
3d:122-review-blends?
3d:116-helix-joint?
3d:123-corner-radii?
3d:124-review-corner-radii?
3d:125-corner-canal?
3d:126-review-corner-canal?
3d:127-corner-three-radii?
3d:128-review-three-radii?
3d:129-three-radii-splice-test?
3d:130-holes?
3d:131-review-holes?
3d:132-hole-native-tests?
3d:140-sheet-booleans?
3d:141-review-sheets?
3d:151-boolean-fixture?
3d:161-stepped-surface-intersection?
3d:162-chunked-validation?
3d:163-stepped-merge-and-close?
3d:164-review-stages?
3d:150-retained-general-booleans?
3d:152-review-general-booleans?
3d:170-retained-fallback-rule?
3d:171-review-fallback-rule?
3d:172-running-indication?
3d:173-running-indication-ui?
3d:174-release-discarded-handles?
3d:174b-review-release?
3d:180-stepped-patterns?
3d:181-stepped-import-export?
3d:181b-review-io?
3d:182-stepped-imprint?
3d:182b-review-imprint?
3d:183-stepped-classification?
3d:184-stepped-stitch?
3d:184b-review-stages?
2d:10-style-operators
2d:12-svg-import
2d:13-editor-limits
2d:13b-editor-limits
2d:15-retained-fallback
2d:14a-drawing-scene-pages
2d:14b-drawing-preview-routes
2d:14c-drawing-exports
2d:14d-flow-pages-and-drawing-laws
2d:14e-page-retries-and-tests
flow:01-shared-direct-rule
flow:02-direct-equals-retained
2d:16-commands-and-clipboard
2d:17-drawing-import
2d:a1-test-repairs
2d:19-journeys-operators
3d:a9-journeys-3d?
"
# <<< PATCH LIST

if [ -n "${PATCHES_C:-}" ]; then
  if [ -e "$here/applied-b.stamp" ]; then patches=$PATCHES_C; else
    [ -n "$check_only" ] || die "apply stack B (apply-b.sh) first"
    if [ -e "$stamp" ]; then patches="$PATCHES_B $PATCHES_C"; else patches="$patches $PATCHES_B $PATCHES_C"; fi
  fi
  stamp="$here/applied-c.stamp"
elif [ -n "${PATCHES_B:-}" ]; then
  if [ -e "$stamp" ]; then patches=$PATCHES_B; else [ -n "$check_only" ] || die "apply stack A (apply-all.sh) first"; patches="$patches $PATCHES_B"; fi
  stamp="$here/applied-b.stamp"
fi
[ -e "$stamp" ] && die "refusing to run twice: $stamp exists"

for entry in $patches; do
  case "$entry" in 3d:*) folder=$here ;; 2d:*) folder=$other ;; flow:*) folder=$flow ;; *) die "bad patch list entry: $entry" ;; esac
  name=${entry#*:}
  case "$name" in *\?) name=${name%?}; [ -f "$folder/$name.patch" ] || continue ;; esac
  [ -f "$folder/$name.patch" ] || die "missing patch: $folder/$name.patch"
  printf '%s\n' "$folder/$name.patch" >> "$list"
done

for found in "$here"/*.patch "$other"/*.patch "$flow"/*.patch; do
  case "$found" in */21-obj-polygon-refusals.patch) continue ;; esac
  grep -Fqx -- "$found" "$list" || printf 'note: not part of this run: %s\n' "$found"
done

total=$(wc -l < "$list" | tr -d ' ')
files="$work/files"
while IFS= read -r diff; do
  awk '/^--- / { old = $0; next } /^\+\+\+ / && old != "" { for (i = 0; i < 2; i++) { line = i ? $0 : old; line = substr(line, 5); sub(/\t.*$/, "", line); sub(/^[^\/]*\//, "", line); print line } } { old = "" }' "$diff"
done < "$list" | sort -u > "$files"

mkdir "$work/before" "$work/tree" || die "cannot prepare the copy"
while IFS= read -r file; do
  [ -f "$root/$file" ] || continue
  folder=$(dirname "$file")
  mkdir -p "$work/before/$folder" "$work/tree/$folder" && cp -p "$root/$file" "$work/before/$file" && cp -p "$work/before/$file" "$work/tree/$file" || die "cannot copy $file"
done < "$files"

apply() {
  number=0
  while IFS= read -r diff; do
    number=$((number + 1))
    if ! (cd "$1" && patch -p1 -f -F0 -E $backup -i "$diff") > "$work/log" 2>&1; then
      grep -v '^patching file' "$work/log" >&2
      printf '%s: patch %s of %s rejected: %s\n' "$2" "$number" "$total" "$diff" >&2
      return 1
    fi
  done < "$list"
}

printf 'dry run: %s patches on a temporary copy\n' "$total"
apply "$work/tree" "dry run" || die "nothing was changed"
printf 'dry run passed\n'
[ -n "$check_only" ] && exit 0

while IFS= read -r file; do
  if [ -f "$work/before/$file" ]; then
    cmp -s "$work/before/$file" "$root/$file" || die "changed during the dry run, nothing was applied: $file"
  else
    [ -e "$root/$file" ] && die "appeared during the dry run, nothing was applied: $file"
  fi
done < "$files"

keep="$here/../🗑️generated"
archive="$keep/apply-backup-$(basename "$stamp" .stamp)-$(date +%Y%m%d-%H%M%S)"
mkdir -p "$keep" && cp "$files" "$archive.files" && tar -czf "$archive.tgz" -C "$work/before" . || die "cannot back up the touched files, nothing was applied"
printf 'backup: %s.tgz (files that existed before), %s.files (every touched file)\n' "$archive" "$archive"
(set -C; date > "$stamp") 2>/dev/null || die "refusing to run twice: $stamp exists"
apply "$root" "live tree" || die "the live tree is partly patched; patches before the rejected one are applied. $stamp blocks a rerun"
printf 'applied %s patches\n' "$total"

cat <<'EOF'

Follow-ups that remain (not run by this script):
1. Lock files, one refresh for both stacks: <ticket>/refresh-locks.sh <minutes> (run <ticket>/bridge-crates.py first if a crate of another machine is missing); confirm with `cargo metadata --locked` for hub, root, ✏️s and framework.
2. Drawing record-spec JSON: 🖊️drawing/🧬️schema/📸️snapshot/🗺️record-spec/🔣️.json, via the stdio/semio record-spec law with SEMIO_RECORD_SPEC_WRITE=1, then restore its annotations.
3. Binary pack fixtures: ✉️base/📚️examples/🖍️sketch/🖼️assets/🎒️.pack.semio and 🖊️mutate-semio-drawing/🎒️.pack.semio.
4. Package the brep, list and bim extensions (🧩️component/🔣️.json), regenerate generation2d descriptors if their tests ask, rebuild the canvas wasm.
5. Nothing is compiled or tested: run the tests named in the notes of both stacks.
EOF
