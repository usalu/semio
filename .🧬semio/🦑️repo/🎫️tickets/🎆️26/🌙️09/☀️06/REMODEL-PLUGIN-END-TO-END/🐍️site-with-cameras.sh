#!/bin/sh
# 📷️ Site build under one hold of the build lock. If 🗑️generated/with-cameras exists when the lock is taken, the camera package is landed first; when the native check then fails, base and the build owners are put back and the site is built without it. Usage (repo root): sh <this file>
ticket="$(cd "$(dirname "$0")" && pwd)"
generated="$ticket/🗑️generated"
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/caffeinate -i /usr/bin/lockf -k "$generated/remodel-turn.lock" /usr/bin/lockf -k "$generated/build.lock" sh "$0" "$@"
export LC_ALL=en_US.UTF-8
log="$generated/full-site-build.log"
keep="$HOME/.rb/work/camera-fallback"
echo "lock $(date +%T)"
cameras=no
if [ -e "$generated/with-cameras" ]; then
  mkdir -p "$keep/base"
  /usr/bin/rsync -a --checksum --delete "$HOME/.rb/work/base/" "$keep/base/" && cp -p "$HOME/.rb/rm/📋️build-owners.json" "$keep/owners-rm.json" && cp -p "$HOME/.rb/pg/📋️build-owners.json" "$keep/owners-pg.json" || { echo "no fallback copy, building without cameras"; }
  if [ -s "$keep/owners-pg.json" ] && python3 -I "$ticket/🐍️land-engine-cameras.py" > "$generated/camera-landing.log" 2>&1; then cameras=yes; else cameras=failed; fi
  echo "camera landing: $cameras; $(tail -1 "$generated/camera-landing.log" | cut -c1-200)"
fi
back() {
  /usr/bin/rsync -a --checksum --delete "$keep/base/" "$HOME/.rb/work/base/"
  cp -p "$keep/owners-rm.json" "$HOME/.rb/rm/📋️build-owners.json"
  cp -p "$keep/owners-pg.json" "$HOME/.rb/pg/📋️build-owners.json"
  echo "cameras taken out again $(date +%T)"
}
[ "$cameras" = failed ] && back
sh "$ticket/🐍️full-site-build.sh"
status=$?
if [ "$cameras" = yes ] && [ "$status" != 0 ] && ! grep -q '^native check exit 0' "$log"; then
  cp "$log" "$generated/full-site-build-cameras.log"
  cp "$generated/playground/recut-check.log" "$generated/recut-check-cameras.log" 2>/dev/null
  back
  sh "$ticket/🐍️full-site-build.sh"
  status=$?
fi
echo "site build exit $status $(date +%T)"
tail -3 "$log"
exit "$status"
