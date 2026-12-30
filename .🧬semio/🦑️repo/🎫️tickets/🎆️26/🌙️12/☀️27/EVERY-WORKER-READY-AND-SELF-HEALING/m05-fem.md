# 🏗️ m05's FEM work: what it is and how it comes over

Written 29 December 2026, 16:52. Data: `~/.local/share/semio/m05-unsent.sqlite` (tables `files`, `texts` (zlib), `verdict`, `joined`, `why`, `overlap`), copied from g1-m05 at 16:27 to 16:41 and refreshed every 50 minutes. Tools: `pack-copy.py`, `refresh-pack.py`, `judge-pack.py`, `join-pack.py`, `join-why.py`, `join-overlap.py`, `m05-own-lines.py`.

## What it is

- g1-m05 (Windows) has sent nothing since about 18 December; its sync has been switched off since the 22nd. It is in use now: tickets `FEM-PRODUCTION-RELEASE-FOR-GIT-HUB-PAGES` and `GET-FEM-PLUGIN-WORKING-END-TO-END`, last page written 16:37 today. Its release r10f stands built in `E:\git\fem.semio-tech.com`.
- On 23 December the session on g1-m14 (`COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR`, `report-live-tree.md` line 299 on) found that live's FEM calls things only m05 has. It put **reduced** files into live so that FEM compiles, kept the replaced ones in `fem-g1-m05-line/`, and noted what is missing until m05's line comes: surface export frames, the analysis ToolRun entry, 3D geometry import, the quality report.
- So m05's text leads in FEM, as m08's did in norm.

## Counts (paths with `🏗️fem`, tickets left out; 17:49, after the look back to 16 December)

| Kind | Files |
|---|---|
| new | 586 |
| edit, live is still its base | 1,275 |
| edit, live went on | 369 |
| old version, or equal to live | 222 |

Of the first 294 joins read (`m05-fem-joins.md`): 260 m05's text whole, 31 with named lines of others, 3 undecided. 74 more are being read.

Names: FEM uses 3,435 names live lacks; 3,242 it defines, 22 stand in 49 framework files of m05 (34 joins, 13 clean, 2 new), the other 171 are test strings and package names. Nothing is missing. Signatures are not covered by this; the compile tells.

## Proposal

1. New files and clean edits: m05's text.
2. The 294: m05's text whole, after reading live's lines that m05 has nowhere (`m05-fem-lines-lost.json`, strongest first). A line of live is taken in only when it is somebody's own later work (a renamed framework function, a fix by g1-m21, g1-m22, g1-m18 or the hub), not when it is part of the reduced build version.
3. FEM needs m05's edits outside its folders (`♾️infinite/🌍️world`, plugin host, store, dev). These are real joins against live's framework; only what FEM names comes with it.
4. The proof is a compile of the FEM crates and their tests, as for norm. Then one landing, with hints in small portions.
5. m05 itself keeps its text and its switched-off sync.

## Agreed with change-sets (17:56)

- Two stages: `m05-fem-framework-stage` (smallest part of the 49 files, each join on live's text of the day; where live's signature changed, live stays and FEM's call is adapted, places written down), then `m05-fem-stage` with FEM's 16 new packages. No lock files. Own list of deletions. Folders that belong together noted; it lands in portions.
- Line ends: 97 clean edits, 153 joins and 46 new files of FEM have Windows ends where live has none: turned when building, except test data on bytes; 257 have them on live too and keep them. No edit is only line ends.
- `MemberLoad` (m05: trapezoidal, from/to, frame) is not `MemberUdl` (live: uniform): neither is renamed; m21's exchange code is adapted.
- For change-sets to read: the three exports m21 and m05 both rewrote (2D geometry, 3D STL ascii, 3D OBJ 3.0).
- The tree is built on the main session's word (room on the hub).
