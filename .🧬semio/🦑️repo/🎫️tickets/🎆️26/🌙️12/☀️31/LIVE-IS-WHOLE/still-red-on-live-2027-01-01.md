# What is still red on live, 1 January 2027, 07:00

*Written 06:15. Results that came after that stand under "Late".*

## In short

- **Repaired on live since yesterday evening:** semio-plugin (02:46:24) and the native folder sync (06:04:25), the two that held up everything.
- **Ready, not landed:** three files that mend three more crates, and the missing files of energy and acoustic. What is missing is a compile over today's live and one test.
- **Still red: 8 places** (PSD was mended by g1-m18 at 06:37). Three are in that stage, one needs a yes for a lock (palette), four hang on unsent work of their authors (XLSX, norm, energy, acoustic).
- **The hub's workspace was closed for `--locked` from 06:13:37 to 06:57:55** and is open again: g1-m01 had given nest two dependencies without the hub's lock, and sent the lock along after an entry. On g1-m17 that took the place of an own, unsent hub lock; its author is told (g1-server-4248).
- **Nobody has seen semio-hub itself or a whole component of the web page build since these mends**, except stdio-binary alone (03:16). The runs for it were broken off by the Macs' memory guards, and since 05:50 people's own work on the Macs comes first, by the user's word; the runs begin by themselves when nobody waits there.

## Still red, by what hangs on each

| # | Crate | Holds up | What is wrong | What happens now |
|---|---|---|---|---|
| 1 | semio-s-spatial-kernel-semio-session | 7 components, at least 152 packages | the B-Rep session does not pass on three methods | stage A, bytes of g1-m17 |
| 2 | XLSX | 14 components | halves of a rework on g1-m11 that was never sent | the author; the question is with the user. By midday the way back is ready: xlsx-way-back-2027-01-01.md |
| 3 | semio-s-plugin-norm-compliance | 6 components, at least 980 packages | live calls `deferred` in the job module, never sent | six files of g1-m08, ready: norm-landing-decision-2027-01-01.md |
| 4 | process3d measure-records | 2 components, 37 packages | one default value must be `const fn` | stage A, bytes of g1-m06 |
| 5 | process3d document-records | 2 components, 36 packages | the same | stage A, bytes of g1-m06 |
| 6 | semio-s-plugin-energy-engine-geometry | 1 component, 113 packages | five files of g1-m15 were never sent | laid byte for byte (`energy-geometry-has-its-files-stage`); compile, then a named yes |
| 7 | palette (from crates.io) | 1 component (animate), 24 packages | the hub's lock pairs 0.7.6 with a derive of 0.7.7 | yes of the coordinating session at 06:20, when green and no running Mac has an own hub lock |
| 8 | PSD document-pixels | – | mended on live by g1-m18 at 06:37:20 | not compiled over live yet |
| 9 | semio-acoustic-simulation | 1 component, 4 packages | a file was never sent | both authors (g1-m21, g1-m06) hold the same text since 06:30; laid as `acoustic-has-its-buffer-stage`; compile and a named yes |

XLSX did not show in tonight's runs, because what lies below it was red first. It is known from play's compile of 02:09.

**Stage A** = since 07:02 `three-mends-below-the-hub-stage`, 3 files, sum db83ccd3dce7e50956a4cae3779de2631169ab5e85ec472fc4afd9aa8798fbe3 (B-Rep in g1-m17's words, both process3d files of g1-m06; PSD is on live). The former stage of four files is void: on Macs that only receive, a landing replaces an own text whole, which change-sets found at 06:57. Exposed is only g1-m03, whose sync is off. Open: a named yes anew, compile (whole-60-stage-2), g1-m06's test, the last look, fast-landings' go.

Found by reading besides: three PDF crates and two test crates of the hub use a crate they do not list. Stages lie ready, not compiled over today's live. Like the folder sync's, they change manifests, so they need their locks along.

## Evidence

| Run | Over | Result |
|---|---|---|
| whole-53-hub-1, 03:52, g1-m22 | live of 03:10, hub and 33 components | 1,424 targets built, 6 red crates |
| whole-57, until 05:40 | my mends, with a lock of their own | 1,079 and 1,312 crates checked in the two halves of the components, 676 under the hub's program; red only norm and energy's geometry. Holds for the mends, NOT for live |
| whole-61, 05:33, g1-m10 | live, its own lock, folder sync mended | green; landed |
| whole-60, until 05:50, g1-m10 | live as it is after both stages, its own lock | hub's program: 738 crates checked, none red, broken off. The four crates of stage A, g1-m06's test and both halves of the components: NOT BEGUN |

## What this does not show

- **Not reached is not green.** A crate above a red one is never compiled; every run so far has named new ones behind the old.
- semio-hub's own program and the 60 components: not checked to the end.
- No tests, no wasm, no linking; other workspaces only as far as the hub builds on them.
- Raster is being worked on by g1-m18 (from 05:36); what is said about it holds for 03:10.
- Package counts come from the hub's lock.
- What was compiled in the night holds for live of before 06:13.

## To decide

1. **Norm's six files:** by a green compile (whole-58, one run allowed), the word of g1-m08's author or the coordinating session's, and the look right before the landing.
2. **Palette in the hub's lock:** yes given at 06:20, on a green compile. To be laid anew on the lock of 06:57:55.
3. **XLSX:** the author's word, or the way back after midday.

How the mends came about: still-red-on-live-how-it-came-2027-01-01.md.

## Late

*06:20, from remote-exec, how far each mend of stage A is shown (none over live yet):*

| Crate | Shown |
|---|---|
| semio-session (B-Rep), process3d measure-records | checked over my mends (whole-57) without an error, but without the line that proves a fresh compile |
| process3d document-records, PSD document-pixels | not reached anywhere |
| the component crates, semio-hub itself, norm with its six files | not reached anywhere |

So stage A does not land before whole-60-stage-2 and g1-m06's test have run. No time can be promised.
