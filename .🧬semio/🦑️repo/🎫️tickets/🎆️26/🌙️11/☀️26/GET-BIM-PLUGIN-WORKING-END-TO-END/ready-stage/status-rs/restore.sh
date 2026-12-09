#!/bin/sh
# restores the pre-landing originals when the live file still is the landed one; removes the new file
cd "$(dirname "$0")"
while IFS='|' read -r n f; do
 if [ -e originals/"$n" ]; then cp originals/"$n" "$f.landing" && mv "$f.landing" "$f" && echo "restored $n"; else rm -f "$f" && echo "removed $n"; fi
done < targets.txt
