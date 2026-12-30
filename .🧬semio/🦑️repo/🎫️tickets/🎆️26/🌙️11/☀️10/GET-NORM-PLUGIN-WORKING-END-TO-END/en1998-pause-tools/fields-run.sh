D=$X/om/fields; rm -rf $D/b/*; for q in $D/a/*; do cp -c -R "$q" $D/b/; done
$PY $X/om/fields.py $D/b > $X/om/fields.log 2>&1 || { tail -5 $X/om/fields.log; exit 1; }
grep "literals\|documents\|labels" $X/om/fields.log
(cd $D/b && $(ls -d /Users/ueli/Library/Caches/semio/runtimes/bun/90987*/bun) $X/twins-gen.ts generate "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998" | head -1)
