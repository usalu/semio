# 🐘️ Work above 1 MiB that we cannot secure

1 January 2027, 19:13. From the whole looks of this evening (`<mac>.not-secured.tsv`). Locks, logs, blocker journals and worker samples are left out. "Live" is the size of the hub's file; "-" means that live has none. That these files are work of people is **inferred** from their places. The mesh verb `read` hands out at most 1 MiB, and the gates on the Macs do not read in parts yet (tried on m20 and m21, 18:24).

| Mac | File | Written | Size | Live |
|---|---|---|---|---|
| m08 | `📕️norm/⚖️compliance/📜️annex-and-tables/🔖️ndp/🔣️.json` | 25.12. 06:59 | 3,939,112 | 2,792,979 |
| m08 | norm, en1994, `🎬️scene/…/🎪️showcase/🔣️.json` | 25.12. 05:27 | 1,608,661 | 0 |
| m08 | norm, din16798, three files of `zone-hourly-comfort` | 23.12. 15:22 | 1.1 to 1.3 million | 570,000 |
| m08 | norm, `mutation-leaf-taxonomy-v1` and `-v2` | 23. and 24.12. | 2,156,636 and 3,047,213 | 2,127,226 and 2,976,622 |
| m08 | `🌎️hub/…/📑️tender/🧩️component/🔣️.json` | 30.12. 18:21 | 3,583,749 | - |
| m08 | `🌎️hub/…/📕️norm/🧩️extensions/` eurocode-ground, product-data | 29.12. 15:07 | 1,252,525 and 1,067,264 | - |
| m08 | the same, energy, eurocode-structural, eurocode, eurocode-materials | 29.12. 15:07 | 1.1 to 1.9 million | 0.5 to 2.5 million |
| m08 | ticket `GET-NORM-PLUGIN-WORKING-END-TO-END`: four patches, one archive | 23.12. | 1.1 to 2.7 million | - |
| m08 | tickets `COMPOSABLE-NORM-PLUGINS`, `TENDER-ARTIFACT-EDITORS`, `INVESTIGATE-G1-M08-FLEET-HEALTH` | 21. to 29.12. | 4.9 to 7.8 million | - |
| m20 | `🌎️hub/…/🀄️wfc/🧩️component/🔣️.json` | 30.12. 10:14 | 2,534,644 | 1,531,358 |
| m20 | ticket `DEV-WFC-…`: `site-release-core-sources.sha256` | 27.12. 15:09 | 3,570,256 | 3,185,909 |
| m02 | ticket `GET-PROCEDURAL-WORKING-END-TO-END`: `generation3d-flow-brep.patch` | 22.12. 19:52 | 1,924,955 | - |
| m21 | `📚️library/🔣️taxonomy.json` | 1.1. 16:11 | 1,444,723 | 1,440,875 |

Probably generated, so not listed above: `build-owners.json`, `dependencies.json`, the schema catalogue, `taxonomy.json` of m08 and the help fixture of m02. Inferred from their names.

**Two ways:** each author keeps a copy outside the repository folder, or the Macs get the gate that reads in parts (stage `mesh-read-parts-stage`, not landed; the coordinating session's word). All nine paused Macs are looked at.

## g1-m03, added 19:42: work of today
**55 files of the staffage catalog** (`🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog`), together 101 MiB; 20 of them written today, the newest at 19:13. Live has 35 of them in another size. Somebody is working on them while the sync there is off, so they reach nobody, and we cannot copy them. Besides: 26 large files in tickets there.

## g1-m06, m11 and m12, added 20:52
- **m06:** `🖼️figures/🏛️old-architecture/🦗️nakagin-capsule-tower.gh`, 23 December, 7.5 MB, and `landings.md` of a ticket.
- **m11:** only `taxonomy.json` of 31 December and a generated list.
- **m12:** 48, of them 31 plants of the staffage catalog (25 November to 2 December, 1.2 to 19 MB), a font and components of pdf and stdio, three base files of a stage. That Mac is far behind the others, so these may be old states. Not compared with live's history.
