# 📦️ How to read the count on the day of the new sync program

Agreed with change-sets on 1 January 2027, 17:57. What is said about the program was read by change-sets in its source and its test, not by me.

- **Program:** `stored-not-entered.py --since="dd.mm.yyyy HH:MM:SS" m14 m10`, with the minute at which the new program started. It asks no Mac; it needs fresh whole looks (`secure-unsent.py look`).
- **Looks:** g1-m10 before L-30, g1-m14 at L-30, g1-m14 at L+60, g1-m10 afterwards. Nothing else from L-30 on.
- **before:** stays, also when everything works. The new program does not send at its first start what lay unsent before. It may fall a little: an old file somebody writes in again is sent.
- **since, stored:** should be near 0 with the new program. This is the sign of success.
- **since, not stored:** may hold files somebody else changed first. They stay on purpose and are listed by the program. So no failure by itself.
- **A file with an older file time that came to the Mac after the start** (copied, unpacked) counts as "before", and is held as well.
- **g1-m14 shows little:** on 1 January at 16:47 it had 6 such texts beside the 32 norm files all Macs have. The real proof is the second Mac, g1-m15.
- **Order of change-sets:** m14, then m15, m21, m10, m07, those only with the command by which authors send their waiting files. There "before" should fall folder by folder.
- **State before all of it:** `stored-not-entered-2027-01-01.log`.
- **Second sign, "resumed (gap)" per hour:** `resumed-per-hour.py m14 m10`, at the same four times. On a Mac with the new program it should go to about 0, except after sleep: it subtracts the time a round spent working (change-sets, read in the source; so since 25 December). Today's program takes a long round for an interruption. g1-m14 shows nothing here, it had none before either; the proof is g1-m15. The piece of log a Mac shows covers minutes to two hours and is printed with it. Before: `resumed-per-hour-2027-01-01.log`.
- **Third sign, sendings over a newer text:** `sent-over-newer.py since "<dd.mm.yyyy HH:MM>"`, counted by sender. Before: 113 from 12:00 to 20:12 on 1 January, g1-m21 48, g1-m01 45, g1-m14 none. With the new program a Mac should send none, neither on an older base nor with base null (change-sets, by trials and source). **So g1-m14 shows nothing here either.** The sign will show on g1-m21 and g1-m01.
- **Not protected as a receiver:** if a Mac with today's program sends an old text, the newer one goes on the new Mac as well (change-sets, 6 of 6 in the trial). Only the hub's part will catch that. A case with another sender is therefore no fault of the new Mac.
