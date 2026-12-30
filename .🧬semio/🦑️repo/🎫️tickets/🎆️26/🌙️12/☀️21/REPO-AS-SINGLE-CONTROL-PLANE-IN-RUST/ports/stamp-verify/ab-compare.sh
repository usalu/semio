B=$(command -v bun || ls $HOME/Library/Caches/semio/runtimes/bun/*/bun | head -1)
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_TEST_PYTHON_BINARY=/Users/ueli/Documents/semio/.venv/bin/python
for side in a b; do
 cd /private/tmp/claude-501/s/021920679700/scratchpad/names/$side
 P="🧰️framework/🔨️modules/🏃️process/🏗️build"; L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
 for d in "$P/📸️checkout-snapshot/🧪️tests" "$P/📜️run-record/🧪️tests" "$L/📸️snapshot"; do
  find "$d" \( -name '*.test.ts' -o -path '*🧪️tests/🟦️.ts' -o -path '*🧪️tests/*/🟦️.ts' \) | sed 's#^#./#' | sort > ../$side.files.tmp
  while IFS= read -r f; do $B test "$f" --timeout 60000 2>&1 | grep '^(fail)\|^ *[0-9]* pass$\|^ *[0-9]* fail$' | sed 's/ \[[0-9.]*m*s\]$//' | sed "s#^#${f#./} :: #"; done < ../$side.files.tmp
 done > ../$side.results
done
