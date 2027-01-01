# Does a Mac's sync round get shorter when none of its new files is left behind? g1-m07, 1 January 2027

**Supposition (change-sets, read in the source of 21 December, 11:26 and 11:45):** one new file that waits for git is enough for the sync to read all journals of all Macs (387 MB) twice in a pass, over the network, and again in the next round.

**Forecast, written down before the clearing (change-sets, 11:45):** with m07 cleared completely, "publish" falls by at least 40 to 60 s and the bursts of about 800 MB stop. If only the bursts stop and the time hardly falls, the larger cause is another one.

**Before, 1 January:** one round 99 to 215 s in "publish"; one burst of about 830 MB from 11:40:07 to 11:40:48, hardly any reading in the minute before; our landings reached it after 15 to 20 minutes.

**What is kept:** `🗑️generated/arrival-lag.tsv` and `.jsonl` (rounds and steps, every two minutes since 11:29), `🗑️generated/store-read.tsv` (MB read, every five minutes since 11:38).

**What can spoil it:** files of m07 that several Macs hold in versions stay there; files nobody names on live are not in my list. The minute its LAST such file is gone is to be written here.
