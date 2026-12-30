F=$X/om/final; P="✏️s/🔌️plugins/📕️norm"; /bin/rm -rf "$F"; mkdir -p "$F/$P/🗿️artifacts"
(cd "/Users/ueli/Documents/semio/$P" && ls -A | grep -v "artifacts\|node_modules\|target" ) | while read d; do cp -c -R "/Users/ueli/Documents/semio/$P/$d" "$F/$P/"; done
ls "/Users/ueli/Documents/semio/$P/🗿️artifacts" | while read d; do cp -c -R "/Users/ueli/Documents/semio/$P/🗿️artifacts/$d" "$F/$P/🗿️artifacts/"; done
find "$F" -type l -exec unlink {} \; ; find "$F" \( -name node_modules -o -name __pycache__ -o -name target \) -type d -prune -exec /bin/rm -rf {} +
