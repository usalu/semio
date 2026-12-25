#!/bin/sh
# 🛬️ Under the held build slot: apply the prepared edits, compile the owning crates with their tests, and take the edits back if they do not compile.
S=/private/tmp/claude-501/s/062377882812/scratchpad
[ "$SLOT" = held ] || { SLOT=held exec lockf -k "$HOME/Library/Caches/semio-gis-build.lock" sh "$0" "$@"; }
export SEMIO_LANGUAGE=en; cd /Users/ueli/Documents/semio || exit 1
python3 $S/patch.py land || exit 1
run() { repo cargo --store=shared --configuration=prototype --parallelism=3 -- "$@" -j 3 --manifest-path Cargo.toml -p semio-framework-value-derive-expansion -p semio-framework-value-derive -p semio-framework-value-intrinsic -p semio-framework-value-native-owned -p semio-framework-value; }
if ! run check --tests --keep-going; then python3 $S/patch.py revert; echo "LAND rolled back"; exit 1; fi
echo "LAND compiled"; run test --no-fail-fast; echo "LAND tests exit $?"
