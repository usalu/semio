#!/bin/sh
# 🧊️ Brings ~/norm-frozen to the next state. usage: next-state.sh [--check] shared | norm <key> [<source folder of a frozen snapshot>] | final (after the last native tests, before the web cores)
set -eu
CHECK=; [ "${1:-}" = --check ] && { CHECK=1; shift; }
LIVE=/Users/ueli/Documents/semio
FROZEN="$HOME/norm-frozen"
T=$(cd "$(dirname "$0")" && pwd)
ARCHIVE="$HOME/norm-proof/frozen-delivered.aar"
TC="$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
P='✏️s/🔌️plugins/📕️norm'
A="$P/📇️registry/🧬️contract/🖥️app-surface"
E="$A/🧰️entity-editing/🧭️interaction-topology"
R='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn'

copy() {
  cmp -s "$LIVE/$1" "$FROZEN/$1" && return 0
  echo "copy $1"
  [ -n "$CHECK" ] || { mkdir -p "$(dirname "$FROZEN/$1")"; cp "$LIVE/$1" "$FROZEN/$1"; }
}

apply() {
  python3 -I "$T/apply-per-file.py" "$FROZEN" "$T/$1" ${CHECK:+--check} || exit 1
}

shared() {
  if [ -f "$ARCHIVE" ]; then echo "archive of the delivered state exists $ARCHIVE"; else
    echo "archive $FROZEN to $ARCHIVE"
    [ -n "$CHECK" ] || aa archive -d "$FROZEN" -o "$ARCHIVE" -a lzfse -t 6 -exclude-name node_modules -exclude-name .venv -exclude-name '🎓️teaching' -exclude-name .cache
  fi
  if [ -e "$FROZEN/🧰️framework/🔨️modules/🧵️job/🌙️deferred/🦀️.rs" ]; then echo "applied already site-display-faults-settle.patch"; else apply site-display-faults-settle.patch; fi
  if grep -q arena_starved_runnable "$FROZEN/$R/🎯️dirty-poll-surfaces/🦀️.rs"; then echo "applied already reactor-arena-frozen.patch"
  elif [ -n "$CHECK" ]; then echo "patch reactor-arena-frozen.patch (after the settle patch)"; else apply reactor-arena-frozen.patch; fi
  copy "$R/🎯️dirty-poll-surfaces/🧪️tests/🍽️arena-starved/🦀️.rs"
  for f in "$E/🦀️.rs" "$E/🌲️rows/🦀️.rs" "$E/🧪️tests/🦀️.rs" \
    "$A/🌲️outliner/🦀️.rs" "$A/🌲️outliner/🪟️window/🦀️.rs" "$A/🌲️outliner/🧪️tests/🔗️selection/🦀️.rs" "$A/🌲️outliner/🧪️tests/🔬️unit/🦀️.rs" \
    "$A/📚️catalogue-and-inspection/🦀️.rs" "$A/🧪️tests/🔬️inspection/🦀️.rs" "$A/🪄️selection-mirror/🦀️.rs" \
    "$A/🪟️visual-windows/🧾️properties/🦀️.rs" "$A/🪟️visual-windows/🧾️properties/🧪️tests/🔬️unit/🦀️.rs" "$A/🪟️visual-windows/🧾️properties/🗃️bulk-inspector/🦀️.rs" \
    "$A/🪟️visual-windows/📈️diagrams2d/🖼️canvas-lowering/🦀️.rs" "$A/🪟️visual-windows/📈️diagrams2d/🧪️tests/🦀️.rs" \
    '🧰️framework/🛍️products/💻️os/🔨️modules/🪡️list-delta/🦀️.rs' "$P/🧪️tests/🧫️fixtures/🪪️document-contract/🔣️.json" \
    "$P/⚖️compliance/🧪️tests/🥣️companion/📦️packages/🦀️rust/Cargo.toml" \
    "$P/⚖️compliance/📜️annex-and-tables/🔖️ndp/🔣️.json" \
    "$P/⚖️compliance/📜️annex-and-tables/🔖️ndp/🗃️table/en1991/🦀️.rs" \
    "$P/⚖️compliance/📜️annex-and-tables/🔖️ndp/🗃️table/din4108/🦀️.rs" \
    "$P/⚖️compliance/🧪️tests/🧫️fixtures/🔖️ndp-annex-differences/🔣️.json" \
    "$P/🔮️oracles/🏃️harness/🔌️adapters/numerical/🐍️.py" \
    "$P/🧮️mechanics/🔲️section/🦀️.rs" "$P/🧮️mechanics/🔲️section/🧊️fem/🦀️.rs" "$P/🧮️mechanics/🧪️tests/🔲️section/🦀️.rs" \
    "$A/🪟️visual-windows/📈️diagrams2d/🧪️tests/🧫️fixtures/🔣️layers.json" \
    "$A/🪟️visual-windows/♿️accessibility/⌨️focus-order/🦀️.rs" "$A/🧰️entity-editing/🧭️host-routes/🦀️.rs" "$A/⌨️shortcut-dispatch/🦀️.rs" "$A/🧪️tests/🧫️fixtures/shortcut-help/🔣️.json" \
    "$P/📇️registry/🧬️contract/🧪️tests/🧫️fixtures/🎯️grip-keyboard/🔣️.json"; do copy "$f"; done
  apply site-display-faults-integer-fields.patch
  apply site-display-faults-base-reds.patch
  apply en1997-compiled-null-default-shared.patch
  apply hub-lock-edges.patch
  apply site-display-faults-vector-rows.patch
  for f in "$P/⚖️compliance/✅️check-results/🦀️.rs" "$A/🌳️report-tree/✅️feedback/🦀️.rs" "$P/🎬️structural-scene/🧰️projection-kit/📶️utilisation/🦀️.rs" \
    "$P/⚖️compliance/📜️annex-and-tables/🔖️ndp/🗃️table/en1990/🦀️.rs"; do copy "$f"; done
  for t in en1995 en1996 din16798 en1999; do copy "$P/⚖️compliance/📜️annex-and-tables/🔖️ndp/🗃️table/$t/🦀️.rs"; done
  S="$A/🧾️panels/🖐️handcrafted-signature/📜️sections"
  for f in "$A/🪟️visual-windows/📈️diagrams2d/🪟️window/🦀️.rs" "$S/🦀️.rs" "$S/🧪️tests/🦀️.rs" \
    "$A/🪟️visual-windows/✅️checks/🦀️.rs" "$A/🪟️visual-windows/✅️checks/🧪️tests/🦀️.rs" \
    "$P/🔮️oracles/🏃️harness/🔌️adapters/sympy/🐍️.py" \
    "$P/🧪️tests/🧫️fixtures/📇️mutation-leaf-taxonomy-v2/🔣️.json" \
    "$A/✏️edit-rules/🎮️commands/🧪️tests/🦀️.rs" "$P/🧪️tests/🧫️fixtures/🌡️temperature-remedy/🔣️.json"; do copy "$f"; done
  echo "refresh $P/Cargo.lock (cargo metadata --offline); ✏️s/Cargo.lock is never regenerated"
  [ -n "$CHECK" ] || (cd "$FROZEN/$P" && CARGO_HOME="$LIVE/.cache/b/r/m/cargo/home" PATH="$TC/bin:$PATH" RUSTC="$TC/bin/rustc" RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER= cargo metadata --offline --format-version 1 >/dev/null)
}

norm() {
  n=$1; case $n in [0-9]*) n="en$n";; esac
  d=$(cd "$LIVE" && ls -d "$P/🗿️artifacts/"*"$n")
  [ "$n" != iso16757 ] || apply iso16757-box-session-epoch.patch
  S=${2:-$LIVE/$d}
  (cd "$S" && find . -type f ! -path '*/target/*' ! -path '*/__pycache__/*' ! -path '*/node_modules/*' ! -path '*/.cache/*' ! -name '*.orig' ! -name '*.rej') | sed 's|^\./||' | while IFS= read -r g; do
    f="$d/$g"
    cmp -s "$S/$g" "$FROZEN/$f" && continue
    case $f in
      */🚪️io/🦀️.rs|*/🚪️io/📦️packages/*/Cargo.toml|*exchange*|*/✏️editor/🦀️.rs|*/👁️viewer/🦀️.rs|*/👁️viewer/*viewport/🦀️.rs) echo "HELD (lines go in singly) $f";;
      *) echo "copy $f"; [ -n "$CHECK" ] || { mkdir -p "$(dirname "$FROZEN/$f")"; cp "$S/$g" "$FROZEN/$f"; };;
    esac
  done
  if grep -q '\.io_entries(' "$FROZEN/$d/🦀️.rs" 2>/dev/null; then echo "drop the foreign io_entries line from $d/🦀️.rs"; [ -n "$CHECK" ] || sed -i '' '/\.io_entries(semio_s_artifact_norm_/d' "$FROZEN/$d/🦀️.rs"; fi
  (cd "$FROZEN" && find "$d" -type f ! -path '*/target/*' ! -path '*/.cache/*') | while IFS= read -r f; do [ -e "$S/${f#"$d"/}" ] || echo "GONE in source (not removed) $f"; done
}

final() {
  apply site-display-faults-open-example-frozen.patch
  apply en1990-remedy-law.patch
  apply checks-window-joint-remedies.patch
  apply case-input-kind.patch
  copy "$A/🕹️direct-manipulation/🧲️snap/🦀️.rs"
  apply vdi3805-shared-clause-without-section.patch
  apply registry-din4108-pages.patch
  apply shared-field-reach-law.patch
  apply registry-en1993.patch
  apply utilisation-text-cap.patch
  apply utilisation-text-cap-2.patch
  apply preview-completes-chosen-section.patch
  apply iso16757-box-session-epoch-2.patch
  apply final-shared-tests.patch
  apply shared-field-reach-law-2.patch
  apply shared-field-reach-law-3.patch
  apply checks-rollup-tick.patch
  apply viewer-raw-names.patch
  apply viewer-raw-names-2.patch
}

case ${1:-} in
  final) final;;
  shared) shared;;
  norm) norm "$2" "${3:-}";;
  *) sed -n 2p "$0"; exit 2;;
esac
