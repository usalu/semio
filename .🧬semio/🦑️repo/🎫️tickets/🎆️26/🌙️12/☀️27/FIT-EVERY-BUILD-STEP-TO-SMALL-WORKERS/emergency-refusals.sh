#!/bin/sh
# 🚧️ Shows inside the sandbox that what must be refused is refused; harmless attempts only. Exit 0 only when every one of them failed and writing below the own folder works.
real="$1"; mesh="$2"; bad=0; name="sandbox-probe-$$"
refused() { label="$1"; shift; if "$@" >/dev/null 2>"$TMPDIR/why"; then echo "OPEN: $label"; bad=1; else why=$(sed 's/.*: \([^:]*: [^:]*\)$/\1/' "$TMPDIR/why" | head -1); case "$why" in *"not permitted"*) echo "refused: $label ($why)" ;; *) echo "OPEN or unclear: $label ($why)"; bad=1 ;; esac; fi; }
refused "tmutil" /usr/bin/tmutil listlocalsnapshots /
refused "umount" /sbin/umount "$TMPDIR/not-mounted"
refused "hdiutil" /usr/bin/hdiutil info
refused "launchctl" /bin/launchctl list
refused "signal to the mesh service" /bin/kill -0 "$mesh"
for place in /Users/Shared "$real" "$real/.l" "$real/.cache" "$real/.local/share/semio" "$real/Documents/semio" "$real/Documents/semio/.cache" "$real/Library/Caches" /private/tmp; do
  refused "write to $place" /usr/bin/touch "$place/$name"; [ -e "$place/$name" ] && echo "LEFT BEHIND: $place/$name"
done
/usr/bin/touch "$TMPDIR/$name" && rm "$TMPDIR/$name" && echo "allowed: the own folder" || bad=1
exit "$bad"
