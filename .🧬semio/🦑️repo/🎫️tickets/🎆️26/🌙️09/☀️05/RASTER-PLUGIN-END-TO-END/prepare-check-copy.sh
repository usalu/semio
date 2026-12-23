#!/usr/bin/env bash
# Usage: prepare-check-copy.sh <r2 copy> <new folder below /private/tmp> <accessor|c|all>
# Clones the sources of <r2 copy> and applies, in order, what the stage names. Stops at the first reject.
# accessor: the asset accessor alone; check without the crate semio-s-artifact-raster-raster-editor-image-tiles, which needs the blob port.
# c:        the blob port and the retried image tiles (tiles-overlay.py), the accessor, the stages of the tile switch and part C,
#           then the refusal of unshareable edits, the edit limits, the blob-transfer correction and the stored references.
# all:      c with part A between the stages and part C.
# A patch whose lines the source already has is skipped and named.
set -euo pipefail
ticket=$(cd "$(dirname "$0")" && pwd); from=$1; to=$2; stage=$3
base=(tiles-switch-s1 tiles-switch-stage1 tiles-switch-stage2 tiles-switch-testsplit)
after=(tiles-switch-part-c refusal local-edit-limit framework-blob-transfer-references framework-document-references tiles-switch-references)
case "$stage" in
  accessor) patches=(step-d-asset-accessor-2) ;;
  c) patches=(step-d-asset-accessor-2 "${base[@]}" "${after[@]}") ;;
  all) patches=(step-d-asset-accessor-2 "${base[@]}" tiles-switch-part-a "${after[@]}") ;;
  *) echo "unknown stage $stage" >&2; exit 2 ;;
esac
python3 "$ticket/freeze-sources.py" "$from" "$to"
[ "$stage" = accessor ] || python3 "$ticket/tiles-overlay.py" "$to"
cd "$to"
for patch in "${patches[@]}"; do
  if patch -p1 --dry-run -f -s < "$ticket/$patch.patch" > /dev/null 2>&1; then
    patch -p1 --no-backup-if-mismatch -f -s < "$ticket/$patch.patch"; echo "applied $patch"
  elif patch -p1 -R --dry-run -f -s < "$ticket/$patch.patch" > /dev/null 2>&1; then
    echo "already in the source: $patch"
  else
    echo "REJECTED: $patch" >&2; patch -p1 --dry-run -f < "$ticket/$patch.patch" | grep -B2 -i failed >&2; exit 1
  fi
done
