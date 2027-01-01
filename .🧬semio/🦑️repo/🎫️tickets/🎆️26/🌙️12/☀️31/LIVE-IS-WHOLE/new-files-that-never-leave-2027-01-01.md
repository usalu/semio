# Why new files stay behind on some Macs, and what it has shut (1 January 2027, 08:50)

**Cause, found by change-sets (08:41) by reading the sync program; the missing answer itself was not seen:** before the sync sends a path no journal knows, it asks git whether the path ever stood in the history, so that an old deleted file does not come back. Git has 10 seconds and at most 64 paths a round. Without an answer nothing is sent, the question comes again next round, and nobody is told. On a loaded Mac the answer may never come in time.

**What speaks for it:** the four files of g1-m10 that were looked up have no entry in any journal. New paths sent today: g1-m16 74, g1-m18 26, g1-m10 7, g1-m07 2. So it depends on the Mac. A rename or a touch does not help.

## What it has shut, or may have

| When | What | Surely this cause? |
|---|---|---|
| 1 January 07:56 to 08:26 | hub and drawing: two manifests of g1-m10 | fits |
| to 08:29 | drawing: session test crate of g1-m10 | fits |
| 08:30 to 08:41 | hub and drawing: thumbnail crate of g1-m10; g1-m18 then wrote a substitute, so two own texts of one path | fits |
| since 31 December 22:39 | energy geometry: five files of g1-m15 | not looked up |
| since 31 December 20:41 | acoustic: analysis_buffer.rs of g1-m21 | not looked up; g1-m06 wrote it a second time |

Not this cause: the hub's old list, which comes back from g1-m18 (07:52 and 08:39) as long as the old eurocode folders lie there.

## The cure

The second sync program keeps git's answer between rounds, sends what neither a journal nor git knows, and says openly what waits. Its tests are green since this morning (change-sets). Its compile check and the yes to install it are open; installing a sync program is the user's decision.

**Until then:** missing-folder-bell.py tells within minutes when live names a crate whose manifest is missing. The files come over byte for byte as a landing, with a named yes each time.

## How many lie there now (1 January, 08:55)

Files that are neither on live nor in any journal and older than ten minutes. **A lower bound:** only folders from which the Mac has sent something in the last two days were looked at, on m01 only 1,500 of 1,767. Names and times only. Not each of them must be meant to go out; some may be unfinished or local. Program: new-files-left-behind.py.

| Mac | Files | under 2 h | 2 to 24 h | over 24 h | Oldest | Where |
|---|---|---|---|---|---|---|
| m01 | 15 | 8 | 7 | 0 | 01 Jan 05:50 | 🪺️nest 8, 🔨️modules 7 |
| m07 | 22 | 19 | 3 | 0 | 01 Jan 06:42 | 🛂️manifest 9, 🔱️trinity 8, 🎭️variants 2, 🗣️dsl 2 |
| m10 | 36 | 22 | 13 | 1 | 22 Dec 17:50 | 🔨️modules 20, 🖍️draw 14, 🗄️stdio 1, 🌍️world 1 |
| m14 | 0 | 0 | 0 | 0 | – | – |
| m15 | 74 | 10 | 64 | 0 | 31 Dec 17:11 | 🔋️energy 42, 🔨️modules 20, 🔤️json 8, 🏙️bim 3 |
| m16 | 0 | 0 | 0 | 0 | – | – |
| m18 | 0 | 0 | 0 | 0 | – | – |
| m21 | 169 | 42 | 127 | 0 | 31 Dec 09:50 | 🔨️modules 60, 🔊️acoustic 51, 🎯️targets 34, 🎥️shooting 6 |
