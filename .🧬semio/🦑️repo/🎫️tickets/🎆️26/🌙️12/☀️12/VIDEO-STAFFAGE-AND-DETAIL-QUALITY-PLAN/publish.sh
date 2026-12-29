#!/bin/zsh
cd /Users/niloufarghandehariyoon/Developer/semio/videos/final/de/speaker
S=${TMPDIR:-/tmp}/semio-final; mkdir -p $S
[ $2/content.mp4 -nt $S/start_$1 ] || { echo "old video, not copied"; exit 1; }
ffmpeg -hide_banner -i $2/content.mp4 -map 0:a -af silencedetect=noise=-45dB:d=2 -f null - 2>&1 | grep -oE "silence_end.*" | awk '{print $5" s ends at "int($2/60)":"int($2%60)}'
cp -c $2/content.mp4 rendered/.new_$1.mp4 && cmp $2/content.mp4 rendered/.new_$1.mp4 && mv -f rendered/.new_$1.mp4 rendered/$3 && ls -la rendered | grep $3 | cut -c50-
