W=$X/om/stated; SS="✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any"
/bin/rm -rf "$W"; mkdir -p "$W"; for t in a b; do cp -c -R "$X/om/rules/b" "$W/$t"; done
find "$W" -type l | head
$PY $X/om/stated.py "$W/b"
