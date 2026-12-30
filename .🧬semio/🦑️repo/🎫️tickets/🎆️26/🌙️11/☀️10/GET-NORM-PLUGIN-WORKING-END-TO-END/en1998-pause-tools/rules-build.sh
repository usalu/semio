W=$X/om/rules; SS="✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any"
/bin/rm -rf "$W"; mkdir -p "$W"; for t in a b; do cp -c -R "$X/om/final" "$W/$t"; done
find "$W" -type l | head
(cd "$W/b" && git apply "$X/om/en1998-rules-before-limits.patch") || exit 1
for f in limits limits2 limits3 limits4 limits5; do $PY $X/om/$f.py "$W/b/$SS" > $X/om/$f.log || { tail -3 $X/om/$f.log; exit 1; }; done
