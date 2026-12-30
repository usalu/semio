#!/bin/sh
# 🆕️ The sweeps of the new build, shortest and most telling first, English before German, one browser at a time.
# usage, from anywhere: sh run-new.sh <tag> [stage number ...]   (no number runs all; `sh run-new.sh list` prints the stages)
T=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
tag=$1
[ $# -gt 0 ] && shift
export PDF_PANE_URL="${PDF_PANE_URL:-http://127.0.0.1:6263/}"
# The new build must not log the old save traces, so no console line is excused.
export PDF_JOURNEY_NOISE="${PDF_JOURNEY_NOISE-}"
stages() {
  # First the eight checks of the engine with the raised history cap; `+` runs two scripts as one step.
  # Documents above 1 MiB do not reopen on it yet: step 8 only records what a person then sees.
  cat <<LIST
sweep-boot en + sweep-persistence local-en reload-en
sweep-many-edits none-140
sweep-photo-sizes jpeg png
sweep-protect protect
sweep-pages long
sweep-large-edits untouched move
sweep-large-edits attach-40kb attach-100kb attach-200kb attach-300kb attach-380kb
sweep-reload-large 1200k
LIST
  # Priority 3, after the eight: the history with an operation that can no longer apply, for compare-reload.ts.
  cat <<LIST
sweep-conflict stale live
LIST
  # Round two, with the full reopening fix.
  cat <<LIST
sweep-reload-large 900k 1200k 3m 8m history
sweep-many-edits end-140 mixed-320
sweep-wide-edit
sweep-large-edits attach merge font
LIST
  for l in en de; do
    cat <<LIST
sweep-boot $l
sweep-persistence local-$l reload-$l title-$l
sweep-persistence tabs-$l stale-$l
sweep-removal redaction-$l
sweep-removal picture-$l
sweep-persistence library-$l corrupt-$l
sweep-fidelity new-$l rich-$l locked-$l
LIST
    [ "$l" = en ] && cat <<LIST
sweep-timings small
sweep-timings long images
probe-memory boot small long images
sweep-dense paths-10000
sweep-dense paths-25000
sweep-dense paths-50000
sweep-dense bookmarks-5000 comments-2000 text-200000
LIST
    cat <<LIST
sweep-wave3 hostile-$l memory-$l fullscreen-$l extract-$l typing-$l
sweep-wave3 photo0-$l photo1-$l photo2-$l photo3-$l photo4-$l
sweep-wave3 certified1field-$l certified1comment-$l certified2field-$l certified2comment-$l certified2text-$l certified3field-$l certified3comment-$l certified3text-$l compare-$l accessibility-$l
sweep-batch2 selection-$l ink-$l crop-$l stamps-$l labels-$l font-$l signatures-$l spread-$l present-$l menu-$l shortcuts-$l
sweep-experience timings-$l dark-$l phone-$l tablet-$l keyboard-$l export-$l password-$l redaction-$l navigation-$l textedit-$l pointer-$l
pdf-pane-journey $l open-$l ops-$l transfer-$l details-$l a11y-$l
LIST
    if [ "$l" = en ]; then cat <<LIST
sweep-content content-en inline-en structure-en props-en images picks selection clipboard-en clipboard-rectangle-en clipboard-selection-en refusals-en
sweep-annotations create annot forms res state glyph fontref mesh
sweep-document docA-en invalid-en inline-en transfer-en export-command-en large-en fixtures-en encrypt-en remove-encryption-en
sweep-views-history view-en obj-en deti-en rev-en pal-en det-en tedit-new-en tedit-overwrite-en tedit-back-en history-filter-en history-withdraw-en history-replay-en hedit-en undo-rail-en undo-keys-en fail-en cancel shell ckpt
sweep-controls controls-en
LIST
    else cat <<LIST
sweep-content content-de inline-de structure-de props-de images-de picks-de selection-de clipboard-de clipboard-rectangle-de clipboard-selection-de refusals-de
sweep-annotations create-de annot-de forms-de res-de state-de glyph-de fontref-de mesh-de
sweep-document docA-de invalid-de inline-de transfer-de export-command-de large-de fixtures-de encrypt-de remove-encryption-de
sweep-views-history view-de obj-de deti-de rev-de pal-de det-de tedit-new-de tedit-overwrite-de tedit-back-de history-filter-de history-withdraw-de history-replay-de hedit-de undo-rail-de undo-keys-de fail-de cancel-de ckpt-de
sweep-controls controls-de
LIST
    fi
  done
}
if [ "$tag" = list ]; then stages | awk '{printf "%2d  %s\n", NR, $0}'; exit 0; fi
[ -n "$tag" ] || { echo "usage: sh run-new.sh <tag> [stage ...] | list"; exit 2; }
case "$tag" in *[!A-Za-z0-9._-]*) echo "Invalid sweep tag: $tag" >&2; exit 2 ;; esac
plan=$(stages)
[ $# -gt 0 ] || set -- $(printf '%s\n' "$plan" | awk '{print NR}')
stage_at() { printf '%s\n' "$plan" | awk -v number="$1" 'NR == number { print; exit }'; }
for n in "$@"; do
  case "$n" in 0*|''|*[!0-9]*) echo "Invalid stage: $n" >&2; exit 2 ;; esac
  [ -n "$(stage_at "$n")" ] || { echo "Unknown stage: $n" >&2; exit 2; }
done
status=0
for n in "$@"; do
  line=$(stage_at "$n")
  echo "== $n $line"
  part=0
  rest=$line
  while [ -n "$rest" ]; do
    part=$((part + 1))
    command=${rest%% + *}
    [ "$command" = "$rest" ] && rest= || rest=${rest#* + }
    name="$tag-$n"
    [ "$part" -gt 1 ] && name="$tag-$n-$part"
    # shellcheck disable=SC2086
    sh "$T/run-one.sh" "$name" $command </dev/null || {
      stage_status=$?
      [ "$status" -ne 0 ] || status=$stage_status
    }
  done
done
exit "$status"
