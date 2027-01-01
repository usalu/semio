# How the mends below the hub came about (1 January 2027, 03:52 to 06:04)

The result stands in still-red-on-live-2027-01-01.md.

## Found at 04:55: two authors made the same mends

Asked of 15 Macs for the six files of the stage: g1-m03 has the same three B-Rep lines (e46c5f81, nothing else changed in that file), g1-m06 the same `const fn` in both process3d files (74193507 with a test, f48686da), g1-m03 the same two words inside larger work of its own. g1-m12 is behind, no own work seen in them. For sync-folder and PSD nobody has an own text.
So the stage to land carries THEIR bytes in these three files and mine for the rest. The code is the same but for doc lines and g1-m06's test, so a compile with my own lines speaks for it except for that test.

The coordinating session has said yes (04:58) under conditions: compile green; g1-m06's test run once; the authors' files unchanged in the last minute; entries for both (made: g1-server-4210 for g1-m03, g1-server-4211 for g1-m06); g1-m03's larger process work joined by the sync without doubled text (asked of change-sets); then the go of fast-landings. g1-m01 and g1-m14 are equal to live in all six files; g1-m04, m05, m09 and m13 were not asked, they do not answer.

## 05:14: what is to land, and why stages 1, 2 and 3 are withdrawn

Stage 2 would have CLOSED the hub's workspace: the new dependency of the folder sync was in no lock. Stage 3 carried the hub's lock along, but g1-m02, g1-m08 and g1-m22 have hub locks of other sizes, probably own ones, that nobody can read from here. It goes without any manifest or lock:

| Stage | Files | Sum | Yes |
|---|---|---|---|
| `hub-red-mends-4-without-locks-stage` | 4: B-Rep (bytes of g1-m03), process3d two (bytes of g1-m06), PSD | dc1fa0684f9781abd2ebf619a4141f2064897cef501245c6ded6003d13934bb7 | 04:58, under conditions |
| `folder-sync-without-a-lock-stage` | 3: the sync passes on two codec readers it already has, the folder sync uses them, staged custody passes on its two names | bcd77e19c386ef0ca4277df76c6955bb5ec99630d75cdb3c4c55f3934f280a35 | yes in advance; **GREEN 05:33** (whole-61, g1-m10, both crates compiled, against live's own lock); handed to fast-landings 05:34; **LANDED 06:04:25** |

**g1-m03's process work is safe (change-sets, 05:36, the sync's own program, the real texts):** 📐️measure-records keeps 109 of 109 own lines and gets 9 of 9; 📐️document-records 34 of 34, 1 of 1; nothing doubled, also after a restart and when it sends. Counter-trial with a copy in the store: nearly all own lines lost. So `exposed-before-a-landing.py` right before the landing is a must.
Still open for the four files: the whole compile, g1-m06's test, that last look, fast-landings' go.

**How the folder sync broke:** g1-m16 had sent the manifest with the dependency on 31 December, 19:13:18. In the same second the hub's sync sent the version before, which it had received, as if it were its own edit, and again at 19:21:00. Not a landing (fast-landings and the coordinating session, by the landing records). With change-sets as a case for the new program.

