cd /Users/ueli/Documents/semio
while :; do
  mount | grep -q 'l/p871e8 ' || { sleep 40; mount | grep -q 'l/p871e8 ' || { echo "$(date +%T) LANE NOT MOUNTED for 40 s"; exit 1; }; }
  f=$(df -m /System/Volumes/Data | tail -1 | awk '{print $4}'); [ "$f" -lt 9000 ] && { echo "$(date +%T) DISK LOW: $f MB"; exit 1; }
  sleep 10
done
