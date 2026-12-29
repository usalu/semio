#!/bin/zsh
cd /Users/niloufarghandehariyoon/Developer/semio
S=${TMPDIR:-/tmp}/semio-final; mkdir -p $S
P=$(ls -d .*semio/*repo/*tickets/*26/*12/*12/VIDEO-STAFFAGE-AND-DETAIL-QUALITY-PLAN)
v=$1; C=videos/final/de/speaker/$2/content.mp4; mark=$S/start_$v; touch $mark
"$P/finals.sh" $v | grep -E "exit|STOP|restoring"
L=videos/logs/final_$v.log
tr '\r' '\n' < $L | grep -a -o "\[chapter\] Complete.*"
tr '\r' '\n' < $L | grep -a -A4 -E "Render failures|exceeds|Incomplete" | cut -c1-200 | head -8
if [ ! $C -nt $mark ]; then echo "NOT ASSEMBLED: $C is the old video"; tr '\r' '\n' < $L | tail -3 | cut -c1-300; exit 1; fi
ls -la $C | cut -c50-
cat $S/$3 | grep spoken | tr -d ':' | awk '{print $1,$2}' | sort > $S/exp_$v.txt
find videos/final/de/speaker/s -name '*.narration.mp3' -newer $mark | while read f; do printf "%s %.0f\n" $(basename "$f" .narration.mp3) $(ffprobe -v error -show_entries format=duration -of csv=p=0 "$f"); done | sort > $S/got_$v.txt
echo "scenes that differ from the measured length:"; join $S/exp_$v.txt $S/got_$v.txt | awk '$3-$2>2 || $2-$3>6'
echo "compared: $(join $S/exp_$v.txt $S/got_$v.txt | wc -l)"
ffprobe -v error -show_entries stream=codec_name,duration -of compact $C
ffmpeg -hide_banner -i $C -map 0:a -af silencedetect=noise=-45dB:d=1.6 -f null - 2>&1 | grep -oE "silence_duration.*" | awk '{n++; if($2>m)m=$2} END{print n+0" silences over 1.6 s, longest "m}'
echo "picture errors: $(ffmpeg -v error -i $C -map 0:v -f null - 2>&1 | grep -vc 'non monotonically')"
df -m /System/Volumes/Data | tail -1 | awk '{print $4" MB free"}'
