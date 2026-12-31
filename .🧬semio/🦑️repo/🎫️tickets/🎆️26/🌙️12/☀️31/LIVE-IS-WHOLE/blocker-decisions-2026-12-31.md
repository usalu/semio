# ⚖️ Decisions on the 56 open blockers, 31 December 2026

Written to the blocker list between 04:33 and 04:46. The proofs are by reading unless a line says measured; no resolved blocker was confirmed by a compile. Longer reasons: `blockers-capacity-`, `blockers-code-`, `blockers-tooling-2026-12-31.md`.

Accepted 24, deferred 2, resolved 9, duplicate 19; without a decision 2: g1-m07-993 (mirrored pipelines) and g1-m18-1329 (Trinity), both wait for a compile.

| Blocker | Decision | Priority | Ticket or duplicate of | Why, owner |
|---|---|---|---|---|
| g1-m07-994 | accepted | p1 | 26/12/27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS | Owner lean-builds. The compiler volume has a fixed size of 16,282 MiB; a release pass that needs 5,740 MiB finds 4,189 and cannot grow it. |
| g1-m15-688 | accepted | p1 | 26/12/27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS | Owner lean-builds. Requests of 4,944 MB (three at once) on a 16 GB machine: the unit must become smaller or be booked at its measured size. |
| g1-m15-691 | accepted | p1 | 26/12/27/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE | Owner change-sets. A lock run over 254 to 258 workspaces keeps nothing when it ends early and begins again at the first. It must keep each finished workspace. The run of 31 December, 04:02, on the hub was lost in the same way. |
| g1-m15-693 | accepted | p1 | 26/09/06/ENERGY-PLUGIN-END-TO-END | Owner: pack JSON in the energy ticket. bulk_run still reads byte by byte and does not quote the paged lookup. |
| g1-m16-1233 | accepted | p1 | 26/12/27/EVERY-WORKER-READY-AND-SELF-HEALING | Owner worker-readiness. Still true on 31 December, 04:30: 13.3 GiB free on g1-m16, swap in use. |
| g1-m18-1334 | accepted | p1 | 26/12/27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS | Owner lean-builds. Light jobs (256 to 512 MB) wait behind requests of 2 to 5 GB on the same machine; small work needs a way in of its own. Thirteen reports of 30 December, 17:52 to 20:27, are gathered here. |
| g1-m18-1342 | accepted | p1 | 26/12/27/EVERY-WORKER-READY-AND-SELF-HEALING | Owner worker-readiness. The refusal is temporary and names its own delay; the readiness stage must wait instead of failing. Remote work must not write into the bare folder of a partition that is not mounted (that half: remote-exec). |
| g1-m21-777 | accepted | p1 | 26/12/31/LIVE-IS-WHOLE | Owner live-is-whole. MCP passes on only lines beginning with [script]; [capacity] waiting is swallowed and the caller sees only running. Native change: publishing needs the user's yes. |
| g1-m21-782 | accepted | p1 | 26/12/27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS | Owner lean-builds. The memory guard ended compiles under pressure; the receipt does not name the event and nothing tries again when memory is back. |
| g1-m03-627 | accepted | p2 | 26/12/27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS | Owner lean-builds. An owner-only task still seems to need the one graph worker when no sealed generation is there (read, not reproduced). |
| g1-m15-671 | accepted | p2 | 26/11/26/GET-BIM-PLUGIN-WORKING-END-TO-END | Owner: BIM ticket. Half landed: the TypeScript side has recentWindowIds, the Rust view model and the second read authority are missing. |
| g1-m15-686 | accepted | p2 | 26/09/06/ENERGY-PLUGIN-END-TO-END | Owner: energy ticket. Measured 275,269 bytes and 4,252 lines. Move coverage with its tests into its own crate. The early check only reports the limit. |
| g1-m15-687 | accepted | p2 | 26/09/06/ENERGY-PLUGIN-END-TO-END | Owner: energy ticket. Measured 325,451 bytes and 4,760 lines, limit 262,144 and 4,000. Split off variation with run-queue, move the root unit tests to their own target. The early check only reports the limit. |
| g1-m15-689 | accepted | p2 | 26/12/27/FAST-LANDINGS-AND-TESTS | Owner fast-landings. land reads only stage.json; the reader for patch-stage.json exists and is used by stage runs only. |
| g1-m15-692 | accepted | p2 | 26/11/26/GET-BIM-PLUGIN-WORKING-END-TO-END | Owner: BIM ticket. Not reproduced, its diagnosis page is not on the hub. First a test that lets the native creator fail and tries again in the same process. |
| g1-m18-1333 | accepted | p2 | 26/10/21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE | Owner: IFC ticket. Preflight and the case check still choose another store than the selector; mend as in its compiler-placement-ingress-audit.md. |
| g1-m18-1335 | accepted | p2 | 26/10/21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE | Owner: IFC ticket. The two-human runner still has no handoff of seed and receipt; the design is in that ticket. |
| g1-m18-1336 | accepted | p2 | 26/12/27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS | Owner lean-builds. A graph read asks for the image of the rust partition although it does not open it. Native change: publishing needs the user's yes. |
| g1-m21-757 | accepted | p2 | 26/11/17/FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI | Owner: shared-border ticket. gesture-scope needs its own small test package. |
| g1-m21-772 | accepted | p2 | 26/12/30/ACOUSTIC-SPATIAL-SOUND-SIMULATION-PLUGIN | Owner: acoustic ticket. The first-step admission of 4,096 bytes is still there; first a test that shows which check rejects the effect. |
| g1-m21-778 | accepted | p2 | 26/12/31/LIVE-IS-WHOLE | Owner live-is-whole. The tool registry pins prettier to package.json, which has no such entry, so no machine can install it. Mend: the entry and bun.lock; every machine then installs again, so it lands when disks allow. |
| g1-server-3886 | accepted | p2 | 26/11/17/FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI | Owner: the author on g1-m21. Live moved on and lacks the refused check (Ajv compile of the contract, one expect). The refused text is kept in the store, blob 1c6699f7428f. Nobody else should choose between the two. |
| g1-m15-690 | accepted | p3 | 26/12/27/FAST-LANDINGS-AND-TESTS | Owner fast-landings. The base check reads synchronously and cannot hear the cancel. Seen once. |
| g1-server-3888 | accepted | p3 | 26/12/27/RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE | Owner remote-exec. The test opens the machine's real store because it sets no SEMIO_CAS_ROOT (inferred cause of the 503). Give it its own store in its scratch folder. |
| g1-m16-1232 | deferred |  |  | Waits for the user: g1-m01 is closed for our jobs and the sync of g1-m12 is off by their decision. No fault in the code. The other workers are opened by worker-readiness. |
| g1-m18-1318 | deferred |  | 26/10/21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE | Waits for the IFC ticket's design of partial-face provenance. The detached panel keeps partial faces out of picking, so nothing is wrong today. |
| g1-m03-628 | resolved |  |  | `barked` is defined before its use since 31 December, 01:27. The test the report asks for does not exist. |
| g1-m10-1102 | resolved |  | 26/12/31/LIVE-IS-WHOLE | Measured 31 December: 250,084 of 262,144 bytes; the query tests are their own target since 30 December, 21:50. At 95 percent of the limit it will come back with little growth. |
| g1-m15-669 | resolved |  | 26/12/31/LIVE-IS-WHOLE | Read on live, 31 December: the BIM release pass issues compiler evidence and fails when none is issued (plugin/build/driver-stages). Not confirmed by a real BIM release run. |
| g1-m15-685 | resolved |  |  | One line of versions of cavities.ts on live, last by g1-m16, 30 December, 19:39. |
| g1-m15-694 | resolved |  |  | sphere-source/contact.ts is on live with the three names its importers ask for; 374 relative imports read, none missing. Bundle not run. |
| g1-m18-1319 | resolved |  | 26/12/31/LIVE-IS-WHOLE | Read on live, 31 December: projection runs in a separate worker, is ended on cancel and refuses a stale result (ifc prototype edition.ts, 253 to 272). No test for it was found. |
| g1-m21-785 | resolved |  | 26/12/31/LIVE-IS-WHOLE | Read on live, 31 December: exact-difference has an effect-funded admission with quote and receipt (admission_demand, admit), changed 30 December, 22:21. Tests not run. |
| g1-server-3882 | resolved |  | 26/12/31/LIVE-IS-WHOLE | The refused change (a converter instead of casts) is in the live text of 30 December, 19:12, under the name fixtureSphere. |
| g1-server-3884 | resolved |  | 26/12/31/LIVE-IS-WHOLE | The refused change (sectionCone) is in the live text of 31 December, 02:51, lines 4 and 27. |
| g1-m07-992 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m10-1097 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m10-1098 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m10-1099 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m10-1100 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m10-1101 | duplicate |  | g1-m21-778 | Same cause: prettier is registered but in no package file. |
| g1-m10-1103 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m18-1337 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m18-1338 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m18-1339 | duplicate |  | g1-m15-688 | Same cause: the booking (2,112 MB) is larger than what the machine can give (1,960 MB). |
| g1-m18-1340 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m18-1341 | duplicate |  | g1-m16-1232 | Same cause: no worker that may take the job. |
| g1-m21-776 | duplicate |  | g1-m21-777 | Same cause, judged by the text. |
| g1-m21-779 | duplicate |  | g1-m21-777 | Same cause, judged by the text. |
| g1-m21-780 | duplicate |  | g1-m21-777 | Same cause, judged by the text. |
| g1-m21-781 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m21-783 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m21-784 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m21-786 | duplicate |  | g1-m21-777 | Same cause: a call that waits for memory shows no reason and leaves no receipt when the caller's time is over. |

## Added on 31 December, 06:25

- **g1-m07-993** (mirrored pipelines): resolved after its landing.
- **g1-m03-630** (solid-cut imports a missing module): resolved by reading; live no longer imports it and the module is there. No graph read confirmed it.
- **g1-m03-629** (`cache gc --host`): accepted, p3, owner worker-readiness. Help and one test expect an option the parser does not have.
- **g1-server-3946** (`plan_task` ran 6,343 s): accepted, p1, owner fast-landings.
- **g1-m18-1329** (Trinity): the two missing crates are on live since 30 December, 17:38, and no manifest below Trinity points to an absent path (read). Still open until `semio-hub-trinity` has compiled.
