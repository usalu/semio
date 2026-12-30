. /private/tmp/claude-501/s/237181587151/scratchpad/env.sh; exec </dev/null; export X PY PYTHONDONTWRITEBYTECODE=1
export BUN=$(ls -d /Users/ueli/Library/Caches/semio/runtimes/bun/90987*/bun) LS="✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any" SEMIO_TOOL_PYTHON=/Users/ueli/Documents/semio/.cache/b/t/m/python/interpreters/cpython-3.14.4-macos-aarch64-none/bin/python3.14
sh $X/om/final-base.sh
. $X/om/cycle.sh
grep -q "^ok  *number-classes" $X/om/all.txt || { echo "base incomplete, no patch written"; exit 1; }
[ -d "$X/om/final/$LS" ] || { echo "no built state"; exit 1; }
clean(){ find "$1" -name __pycache__ -type d -prune -exec /bin/rm -rf {} +; }
clean $X/om/final
(cd $X/om/final; $BUN $X/om/shims.ts $X/om/final "✏️s/🔌️plugins/📕️norm" | tail -3; LS="🧰️framework/📦️packages/🟦️typescript/🚪️io/🪶️sqlite-snapshot/🔢️ieee754" $BUN $X/om/shims.ts $X/om/final "🧰️framework" | tail -2)
echo "== rules"; sh $X/om/rules-build.sh || exit 1; cd $X/om/rules || exit 1; clean .
git -c core.quotepath=false diff --no-index --no-prefix --no-renames --no-color a b > $X/om/new.patch; [ -s $X/om/new.patch ] && [ $(grep -c "^diff " $X/om/new.patch) -lt 200 ] || exit 1; cp $X/om/new.patch "$T/en1998-rules.patch"; grep -c "^diff " "$T/en1998-rules.patch"
(cd "b/$LS" && $PY $X/rowcheck.py)
echo "== stated"; sh $X/om/stated-check.sh > $X/om/stated-check.txt 2>&1
sh $X/om/docs-check.sh $X/om/stated/b
cd $X/om/stated && [ -d "b/$LS" ] || exit 1; clean .; git -c core.quotepath=false diff --no-index --no-prefix --no-renames --no-color a b > $X/om/new.patch; [ -s $X/om/new.patch ] && [ $(grep -c "^diff " $X/om/new.patch) -lt 200 ] || exit 1; cp $X/om/new.patch "$T/stated-zeros-en1998.patch"; grep -c "^diff " "$T/stated-zeros-en1998.patch"
echo "== rehearse"; /bin/rm -rf $X/om/reh; cp -c -R $X/om/final $X/om/reh; cd $X/om/reh || exit 1
for p in en1998-rules stated-zeros-en1998; do git apply --check "$T/$p.patch" && git apply "$T/$p.patch" && echo "$p applied"; done
diff -rq . $X/om/stated/b | head -5; echo "differences to the built state: $(diff -rq . $X/om/stated/b | wc -l)"
git apply -R "$T/stated-zeros-en1998.patch"; git apply -R "$T/en1998-rules.patch"; echo "after undo: $(diff -rq . $X/om/final | wc -l)"
echo finished
