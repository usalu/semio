# 💰 What each switched-off Mac's way back costs

Counted 2 January, 07:43 to 07:55, from worker-readiness' records. Code files only: texts written on that Mac, never sent, that stand over ANOTHER text on live. The five middle columns add up to that number; the lines are those that stand nowhere in live's file, blanks aside. **A line is not a loss: it may be an older form of one on live.** So this measures how much there is to read, not how much is missing.

| Mac | Record of | Over another text | nothing beyond live | 1 to 5 lines | 6 to 30 | more than 30 | lock or generated | new code files |
|---|---|---|---|---|---|---|---|---|
| g1-m01 | 02.01. 07:19 | 51 | 0 | 25 | 20 | 6 | 0 | 33 |
| g1-m02 | 01.01. 18:30 | 1954 | 52 | 741 | 676 | 306 | 179 | 2174 |
| g1-m03 | 01.01. 19:36 | 472 | 48 | 197 | 119 | 88 | 20 | 2436 |
| g1-m06 | 01.01. 20:07 | 490 | 5 | 228 | 187 | 69 | 1 | 1880 |
| g1-m08 | 01.01. 19:02 | 2160 | 38 | 932 | 740 | 268 | 182 | 2345 |
| g1-m11 | 01.01. 20:23 | 1098 | 10 | 548 | 379 | 155 | 6 | 1970 |
| g1-m12 | 01.01. 20:49 | 2084 | 26 | 738 | 696 | 443 | 181 | 1526 |
| g1-m15 | 02.01. 06:50 | 73 | 4 | 32 | 20 | 16 | 1 | 104 |
| g1-m17 | 01.01. 17:34 | 639 | 6 | 313 | 224 | 88 | 8 | 813 |
| g1-m20 | 01.01. 17:53 | 501 | 8 | 252 | 193 | 42 | 6 | 1841 |
| g1-m21 | 02.01. 07:27 | 758 | 26 | 322 | 305 | 92 | 13 | 1064 |
| g1-m22 | 01.01. 18:11 | 419 | 7 | 178 | 144 | 59 | 31 | 348 |
| **all** | | **10699** | 230 | 4506 | 3703 | 1632 | 628 | 16534 |

g1-m05 has no record. The records of nine Macs are of 1 January; those of g1-m01, g1-m15 and g1-m21 are of today.

**What it is not:** old states of our history. Git knows only a handful of these texts (control: 200 of 200 committed ones), and nearly all stand on one Mac only.

**Where the 1,632 texts with more than 30 lines stand**, on 1,418 paths: the renderer 471, the plugin 166, stdio 153, the store 111, the repo library 102, Process 69, Architect 41, Note 36, Sourcing 32, the rest below 30 each. 165 of the paths have such a text on two or more Macs.

**A cheap order of reading:** first locks and generated files (nothing to read, Cargo and the tools write them), then "nothing beyond live" (live's text may simply lie there), then the new files that live names, then area by area the texts with more than 30 lines, newest first. The short ones last, by program where a three-way join has no clash.

Programs: `before-its-sync-goes-on.py`, `own-work-or-old-state.py`, `what-it-holds-beyond-live.py`.
