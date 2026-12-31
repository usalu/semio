# 💽️ g1-m03 has no room and has stopped keeping up: what may go? (31 December 2026, 05:16)

**In short:** g1-m03 has 2.7 GiB free of 228. Below about 4.3 it takes in no new files. Somebody works there, so its edits can replace newer texts of others. Our clean-up has nothing left there. About 10 GiB more would be a safe distance.

**Measured:** free room between 1.1 and 5.9 GiB since last night; 494 files waiting at 05:13; since 30 December 10 files of others had lines overwritten from there (upper bound, change-sets). Dry run of our six clean-up classes: 0 bytes.

| Way | Gain | Whose | What it costs, what is open |
|---|---|---|---|
| A. Something of the person's own on that Mac | iOS simulator system 8.3; Android 4.6 and 1.4; simulators 3.0 (sizes only, nobody looked inside) | the person there | can be downloaded again if not in use; **whether it is in use is not known**. Nobody may do it from here; it has to be done at that Mac, against your rule of 30 December that nobody is asked to do that |
| B. The old git pack | about 8 | ours, on all Macs | the way is not tried yet; you get a question of its own |
| C. Compiler image | up to 5.4 | ours | in use; needs the new native program, and costs a cold build |
| D. Until then: no builds of the fleet's own on g1-m03 | keeps it from shrinking further | ours | it already takes no compile units; the person's own builds stay |

**No question any more (06:25).** The earlier question, whether the person at g1-m03 may be asked to free 10 GiB, is withdrawn: nobody there is asked, and nothing there is touched. Way B gets a question of its own once it is tried. The other way: the waiting files are brought over to the hub by change-sets (word of the coordinating session).

**Correction, 06:20:** 106 files on g1-m03 were called obsolete for a while. That was wrong: it is work that exists only on that Mac (corrected by change-sets). Nothing of it may be moved or cleaned. The question about it was taken back before it was answered, and nothing was moved.

**Added 05:27:** room alone is not enough. From 05:18:50 to 05:24:40 the machine had 8.7 down to 4.3 GiB free, and only 9 of 494 waiting files went in, because one sync round takes 6 minutes: 249 new files there wait for git's history. change-sets is asked to bring them over; that needs no decision of yours. **Corrected 05:50:** the room swings by about 3 GiB every twelve minutes because of one of OUR programs: the helper server that every AI session starts builds its program there again and again without finishing. That can be repaired without the person there. It would keep about 3 GiB steady; whether that is enough to stay above 4.3 is open.
