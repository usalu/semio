#!/bin/zsh
# usage: RS80-swap.sh <id>  swaps /Users/ueli/semio-wave-sp/1206/RS80/<id> into the queue's stage dir for <id>
T=${0:A:h:h}; id=$1; new=/Users/ueli/semio-wave-sp/1206/RS80/$id
old=$(awk -v i=$id '$1==i{print $2}' $T/🧰️scripts/H403/queue.txt)
[ -n "$old" ] && [ -d "$new" ] || { echo "missing"; exit 1; }
[ -s $new.conflicts ] && { echo "unresolved conflicts list non-empty"; exit 1; }
/usr/bin/grep -rlq '^<<<<<<< stage' $new/tree && { echo "markers left"; exit 1; }
if /usr/bin/grep START $T/🗑️generated/H403/train.log | /usr/bin/grep -v -F "$(/usr/bin/grep END $T/🗑️generated/H403/train.log | awk '{print $2}' | sed 's/^/ /' | head -0)" | tail -3 | /usr/bin/grep -q -F "$old"; then echo "possibly in flight: check"; fi
mv $old $old.RS80old && mv $new $old && mv $old.RS80old /Users/ueli/semio-wave-sp/1206/RS80/$id.old && echo swapped $old
