#!/bin/zsh
T=/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION
G=$T/wave-1127/🗑️generated/H309
rm -f $G/drv-$1.done
{ sed -n 1,5p $T/🧰️scripts/H309/drive.sh; grep -E "^\[ -f \\\$G/drv-$1\.done" $T/🧰️scripts/H309/drive.sh; echo 'echo ALLDONE >> $G/driver.log'; } > $G/one-$1.sh
zsh $G/one-$1.sh
tail -1 $G/driver.log
