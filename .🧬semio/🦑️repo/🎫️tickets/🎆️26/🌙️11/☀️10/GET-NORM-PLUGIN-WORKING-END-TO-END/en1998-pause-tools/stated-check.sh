. /private/tmp/claude-501/s/237181587151/scratchpad/env.sh; exec </dev/null; export X PY
export BUN=$(ls -d /Users/ueli/Library/Caches/semio/runtimes/bun/90987*/bun) LS="✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any" SEMIO_TOOL_PYTHON=/Users/ueli/Documents/semio/.cache/b/t/m/python/interpreters/cpython-3.14.4-macos-aarch64-none/bin/python3.14
N="✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998"
sh $X/om/stated-build.sh || exit 1
cd $X/om/stated/b; $BUN $X/twins-gen.ts generate "$N" | grep "\.rs$"; $BUN $X/twins-gen.ts check "$N" | tail -4
grep -A3 -B3 "pub stated_zeros" "$LS/🧬️schema/📸️snapshot/🦀️.rs"
(cd "$LS"; $PY $X/rowcheck.py)
/bin/rm -rf $X/om/stated-ts; cp -c -R $X/om/stated/b $X/om/stated-ts
sh $X/om/ts-tree.sh $X/om/stated-ts
sh $X/om/ts.sh $X/om/stated-ts; cd $X/om/stated-ts; sh $X/om/shared.sh
