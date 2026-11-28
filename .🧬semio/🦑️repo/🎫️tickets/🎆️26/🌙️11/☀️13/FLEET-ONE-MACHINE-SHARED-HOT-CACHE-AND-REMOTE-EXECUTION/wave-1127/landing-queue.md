# 🛬️ Landing Queue: Wave 1127 (lane A12)

Read-only manifest, 11/28, built from `result-H78`…`result-H170`, `coordination.md` (14:25 entry onward), `result-H120` and `result-H129` (landed and red lists). Nothing was landed, built or tested. Scan script: `SP/A12/build.py`, table writer `SP/A12/gen.py`.

- SP = `/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad`
- T = `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION`
- Live candidate stages: **83** (**74** batchable now, **9** waiting for lane H172)
- Batches: **20** (max 4 stages each, mutually file-disjoint, land-order constraints respected)
- File count = files in the stage `tree/` (authoritative, includes new files), else `bases` plus `deletes` from `stage.json`. Stages without `stage.json` are walked and flagged.
- Proof vocabulary is the one each result file uses: `proven on workers`, `unproven` (with the reason), `cargo check pending`.

## 1. Ordered batches

Batch order follows the priority list: (a) graph proof read (H124 C, H131 H112, H151), (b) fleet function, (c) test repair. Dependencies that are not yet live are enforced: a stage lands only in a batch after its prerequisite stage.

| batch | stage | lane | files | constraints | proof state |
|---|---|---|---|---|---|
| 1 | `SP/H124/stage-C` | H124 | 4 | overlay holds owner-registry manifests; land before B | unproven (checkC1 green once; red on load only, rerun alone) |
| 1 | `SP/H151/stage` | H151 | 23 | supersedes H141 and H132; PARTIAL scope | unproven (wiring partial; last attempt stopped at 3072 MB ceiling; gate check pending) |
| 1 | `SP/H109/stage-H109` | H109 | 10 | none | unproven (repo land check green on coordinator 02:05, not on workers) |
| 1 | `T/🧰️scripts/H87/stage-heal.patch` | H87 heal | 3 | patch file in ticket, not an SP stage dir | unproven (coordinator revoked 17:00 landing; freeze) |
| 2 | `SP/H131/stage-H112` | H131 | 26 | after H124/stage-C; replaces H112 stage; land C first | unproven (gate check pending; overlay-gap red fixed by stage-C) |
| 2 | `SP/H169/stage` | H169 | 17 | supersedes H142/stage (slice 2); do not land H142/stage | unproven (typecheck passed on worker g1-m15 in overlay; tests not run) |
| 2 | `SP/H140/stage` | H140 | 18 | none | unproven (typecheck and tests never finished) |
| 2 | `SP/H133/stage-mcp` | H133 | 8 | independent of H124 | unproven (gate check pending) |
| 3 | `SP/H124/stage-B` | H124 | 43 | after H124/stage-C; H118 on live land code; land after C | unproven (all gates green except one test that needs stage-C live) |
| 3 | `SP/H133/stage-sweep` | H133 | 17 | after H124 stage-A (landed): constraint met | unproven (gate check pending) |
| 3 | `SP/H161/stage-1` | H161 | 7 | NO stage.json: file list from directory walk | proven on workers (proof overlay, idle workers) |
| 3 | `SP/H170/stage` | H170 | 13 | H173 would supersede H170 (no H173 result yet) | unproven (tests proven on workers g1-m11/g1-m12; typecheck not run) |
| 4 | `SP/H156/stage` | H156 | 26 | after H133/stage-mcp; supersedes H150/stage | unproven (gate check pending; Go e2e proven only in halves) |
| 4 | `SP/H127/stage` | H127 | 4 | none | unproven (fix green; gate red for two pre-existing unrelated reasons) |
| 4 | `SP/H107/stage-H98` | H107 | 3 | restage on live; replaces the T/ scripts/H98 tree | unproven (repo land check green on coordinator; no worker proof) |
| 4 | `SP/H94/stage-H94` | H94 | 15 | none | unproven (land check green on coordinator; gates on overlay not run) |
| 5 | `SP/H91/stage` | H91 | 27 | none | unproven (one base stale: needs --rebase) |
| 5 | `SP/H121/stage-H90` | H121 | 13 | replaces H90/stage-H90 and H107/stage-H90 | unproven (typecheck passed; tests red only on overlay/load classes) |
| 5 | `SP/H103/s1` | H103 | 5 | none | unproven (tests gate: one lease-admission test fails identically on live) |
| 5 | `SP/H111/stage2` | H111 | 1 | 1 file on top of landed H110 | unproven (typecheck passed; 20 pass 0 fail locally) |
| 6 | `SP/H103/s2` | H103 | 11 | after H103/s1; order s1 then s2 assumed from numbering | unproven (flag off) |
| 6 | `SP/H106/stage` | H106 | 2 | none | unproven (tested only through overlay) |
| 6 | `SP/H100/stage-H100` | H100 | 44 | 30 changed + 14 new; patch T/…/H100/H100.patch | unproven (staged only; full freeze) |
| 6 | `T/🧰️scripts/H99/landing.patch` | H99 | 7 | patch file in ticket; gismap-tiles-carve.patch in same folder not classified | unproven (scratch overlay proofs only) |
| 7 | `T/🧰️scripts/H105/stage4-uploader-spill` | H105 | 9 | changeset B of H105; A (stage3-cas-outage) APPLIED manually | unproven (typecheck passed; spill test passes in overlay) |
| 7 | `SP/H116/stage-H116` | H116 | 239 | 239 files; enables H119 clean and H128 | unproven (preload laws 8/0 in stage tree; 21 flagged files not run) |
| 7 | `SP/H143/stage-1` | H143 | 2 | none | proven on workers (idle workers via proof overlay) |
| 7 | `SP/H143/stage-2` | H143 | 5 | none | proven on workers (idle workers via proof overlay) |
| 8 | `SP/H119/stage-H119-clean` | H119 | 20 | after H116/stage-H116; after H116 | unproven |
| 8 | `SP/H143/stage-3` | H143 | 1 | none | proven on workers (idle workers via proof overlay) |
| 8 | `SP/H145/stage-1` | H145 | 3 | none | proven on workers (proof overlay) |
| 8 | `SP/H145/stage-2` | H145 | 3 | dataset helper for H158 stage-4 | proven on workers (context 13/13, paths 10/10) |
| 9 | `SP/H128/stage-H128` | H128 | 14 | after H124/stage-C, H116/stage-H116, H119/stage-H119-clean; declared preload; after C, H116, H119-clean | unproven |
| 9 | `SP/H145/stage-3` | H145 | 2 | none | proven on workers (proof overlay) |
| 9 | `SP/H148/stage-1` | H148 | 3 | none | proven on workers (receipt and capture, 85/0) |
| 9 | `SP/H148/stage-4` | H148 | 9 | machine-state sites to machinePathV1 | unproven |
| 10 | `SP/H148/stage-5` | H148 | 2 | none | proven on workers (sites test 5/5) |
| 10 | `SP/H144/stage-1` | H144 | 9 | carries H138 9 files unchanged | unproven (reads live root sources) |
| 10 | `SP/H144/stage-2` | H144 | 16 | none | proven on workers per file, exceptions in H144 table |
| 10 | `SP/H144/stage-3` | H144 | 6 | none | unproven (bug fixed, not proven) |
| 11 | `SP/H144/stage-4` | H144 | 3 | none | unproven (unprovable off live root) |
| 11 | `SP/H149/stage-1` | H149 | 2 | none | unproven (docs; law scans live repo) |
| 11 | `SP/H149/stage-2` | H149 | 1 | none | proven on workers (one test, g1-m10) |
| 11 | `SP/H154/stage-1` | H154 | 6 | lane retired to H161 for unit-cache keys | unproven |
| 12 | `SP/H154/stage-2` | H154 | 5 | none | proven on workers (idle g1-m10/g1-m13/g1-m15) |
| 12 | `SP/H157/stage-1` | H157 | 16 | replaces H147 stage-3 (manifestless pair) | unproven (overlay fixes not re-run) |
| 12 | `SP/H157/stage-2` | H157 | 6 | replaces H147 stage-3 and H147 stage-2 fixture | unproven |
| 12 | `SP/H158/stage-1` | H158 | 5 | redo of H145 stage-4 | unproven |
| 13 | `SP/H158/stage-2` | H158 | 3 | none | unproven |
| 13 | `SP/H158/stage-3` | H158 | 2 | none | unproven |
| 13 | `SP/H158/stage-4` | H158 | 1 | after H145/stage-2; after H145 stage-2 (dataset helper) | unproven |
| 13 | `SP/H158/stage-5` | H158 | 1 | none | unproven (cannot be proven by overlay) |
| 14 | `SP/H162/stage-1` | H162 | 9 | supersedes H148 stage-2 | unproven |
| 14 | `SP/H162/stage-2` | H162 | 1 | supersedes H148 stage-3 | unproven (read-checked only) |
| 14 | `SP/H162/stage-3` | H162 | 6 | none | unproven |
| 14 | `SP/H162/stage-4` | H162 | 2 | none | unproven |
| 15 | `SP/H164/stage-1` | H164 | 5 | re-based H153 stage-1 | unproven (gate check pending) |
| 15 | `SP/H164/stage-2` | H164 | 1 | re-based H153 stage-2 | proven on workers (H153 stage-2 content, 7/7 on g1-m12) |
| 15 | `SP/H164/stage-3` | H164 | 1 | re-based H153 stage-3 | proven on workers (H153 stage-3, 15/15 and 6/6) |
| 15 | `SP/H164/stage-4` | H164 | 2 | re-based H153 stage-4 | unproven |
| 16 | `SP/H164/stage-6` | H164 | 5 | none | unproven |
| 16 | `SP/H164/stage-7` | H164 | 3 | none | unproven |
| 16 | `SP/H166/stage-1` | H166 | 4 | none | cargo check pending |
| 16 | `SP/H166/stage-2` | H166 | 2 | after H157/stage-2; after H157 stage-2 | proven on workers (9 pass) |
| 17 | `SP/H166/stage-3` | H166 | 1 | none | unproven |
| 17 | `SP/H136/stage-2` | H136 | 4 | lane retired to H149 | unproven (not proven green on a worker) |
| 17 | `SP/H134/stage-4` | H134 | 2 | none | unproven (local check green) |
| 17 | `SP/H146/stage-1b` | H146 | 209 | copy of H134 stage-1b | unproven (TS codemod, 910 files) |
| 18 | `SP/H146/stage-1c` | H146 | 599 | copy of H134 stage-1c | unproven (TS codemod, 910 files) |
| 18 | `SP/H146/stage-1d` | H146 | 61 | copy of H134 stage-1d | unproven (TS codemod, 910 files) |
| 18 | `SP/H163/stage-1` | H163 | 15 | supersedes H152 stage-1 | unproven (no worker headroom) |
| 19 | `SP/H152/stage-3` | H152 | 27 | after H163/stage-1; lands order 2, after H163 stage-1 | unproven (static scan on worker; dynamic partial) |
| 19 | `SP/H146/stage-1a` | H146 | 41 | after H146/stage-1b, H146/stage-1c, H146/stage-1d; LAND LAST of 1a-1d | unproven (TS codemod, 910 files) |
| 20 | `SP/H163/stage-2` | H163 | 9 | after H163/stage-1, H152/stage-3; after H163 stage-1 and H152 stage-3 | unproven (no worker headroom) |

Batch contents at a glance: B1: 4; B2: 4; B3: 4; B4: 4; B5: 4; B6: 4; B7: 4; B8: 4; B9: 4; B10: 4; B11: 4; B12: 4; B13: 4; B14: 4; B15: 4; B16: 4; B17: 4; B18: 3; B19: 2; B20: 1.

## 2. Superseded, landed, held, waiting and not-ready stages

| status | stage | reason |
|---|---|---|
| WAIT H172 | `SP/H159/stage-1` | offload stack: wait for lane H172 (SP/H172/s*); 18 files; unproven (gate check pending; supersedes H146 stage-offload) |
| WAIT H172 | `SP/H159/stage-2` | offload stack: wait for lane H172 (SP/H172/s*); 3 files; unproven (gate check pending) |
| WAIT H172 | `SP/H159/stage-3` | offload stack: wait for lane H172 (SP/H172/s*); 1 files; unproven (gate check pending) |
| WAIT H172 | `SP/H167/stage-admission` | offload stack: wait for lane H172 (SP/H172/s*); 24 files; unproven (proof on fleet workers, see H167) |
| WAIT H172 | `SP/H167/stage-worker` | offload stack: wait for lane H172 (SP/H172/s*); 5 files; unproven (one refusal; see H167) |
| WAIT H172 | `SP/H165/stage` | offload stack: wait for lane H172 (SP/H172/s*); 17 files; unproven (gate check pending) |
| WAIT H172 | `SP/H146/stage-collect` | offload stack: wait for lane H172 (SP/H172/s*); 2 files; proven on workers (volume-floor tests 9/9 on g1-m10 via overlay) |
| WAIT H172 | `SP/H160/stage-compaction` | offload stack: wait for lane H172 (SP/H172/s*); 5 files; proven on fleet workers via proof overlay |
| WAIT H172 | `SP/H160/stage-typecheck` | offload stack: wait for lane H172 (SP/H172/s*); 4 files; proven on fleet workers via proof overlay |
| HELD | `H116/stage-H116b` | bunfig arms preload for every bun test; only after census clean |
| HELD | `H119/stage-H119-gated` | held by coordinator |
| HELD | `H160/stage-worker` | not ready (e2e proof failed); superseded by H167/stage-worker |
| HELD | `H164/stage-5` | NOT ready (private invocation, worker proof pending) |
| HELD | `H136/stage-1` | NOT ready (overlay run still failed); lane retired to H149 |
| HELD | `H145/stage-4` | NOT ready (not green on a worker); redone as H158/stage-1 |
| HELD | `H128/stage-H128-tests` | held (stale-test stage; land after H128 stage-H128 decision) |
| NOT READY | `H122/stage-H122` | result: NOT ready as is (needs images-test typing fix and re-check); contains H113 changes |
| NOT READY | `H125 part B` | not staged: admission/🟦️.ts waits for capacity spare >= 1.6 GB |
| NOT READY | `H88 wiring (admission/🟦️.ts)` | no stage dir in results; rides with H125 part B |
| NOT READY | `H78/stage.py` | script that writes patched copies, not a stage dir; land after seal, output not generated |
| NOT READY | `H82/f5.patch` | patch in ticket (graph inference code, seal window); not a stage dir |
| NOT READY | `H89/stageS` | fix staged, not live per H89; later rounds landed (stageR); status unclear, not in 14:25+ coordination |
| NOT READY | `H86/stage` | diagnostic units probe stage; no product landing intended |
| NOT READY | `H111/stage` | verification-only: touches 12 live files by a trailing newline; no product change |
| NOT READY | `H93, H102` | design and prototype only; no stage dir |
| NOT READY | `H140 m13/m04 cleanup` | operational, no stage |
| SUPERSEDED or LANDED | `H141/stage` | superseded by H151/stage |
| SUPERSEDED or LANDED | `H132/stage` | superseded by H151/stage (result: not ready) |
| SUPERSEDED or LANDED | `H150/stage` | superseded by H156/stage |
| SUPERSEDED or LANDED | `H142/stage` | superseded by H169/stage (slice 2); do NOT land |
| SUPERSEDED or LANDED | `H142/stage-worker` | LANDED (slice 1, stage-worker-20261128T170523-a2271f) |
| SUPERSEDED or LANDED | `H130/stage` | LANDED 17:11 (stage-20261128T161101-0732d4) |
| SUPERSEDED or LANDED | `H126/stage` | superseded by H130 (landed) |
| SUPERSEDED or LANDED | `H124/stage-A` | LANDED 16:09 (stage-H114-20261128T150950-4a9794) |
| SUPERSEDED or LANDED | `H114/stage-H114` | superseded by H124 stage-A (landed) |
| SUPERSEDED or LANDED | `H95/run` | superseded by H114, landed via H124 stage-A |
| SUPERSEDED or LANDED | `H118/stage-H118` | superseded by H124 stage-B |
| SUPERSEDED or LANDED | `H112/stage` | superseded by H131/stage-H112 |
| SUPERSEDED or LANDED | `H92/stage` | superseded by H131/stage-H92 |
| SUPERSEDED or LANDED | `H107/stage-H92` | superseded by H131/stage-H92 |
| SUPERSEDED or LANDED | `H107/stage-H90` | superseded by H121/stage-H90 |
| SUPERSEDED or LANDED | `H90/stage-H90` | superseded by H121/stage-H90 |
| SUPERSEDED or LANDED | `H107/stage-H96` | LANDED via H121/stage-H96 (12:10) |
| SUPERSEDED or LANDED | `H121/stage-H96` | LANDED 12:10 (stage-20261128T111022-497e5b) |
| SUPERSEDED or LANDED | `H96/land` | LANDED via H121/stage-H96 |
| SUPERSEDED or LANDED | `H107/stage-state` | landed per H121 text (machine-state files live); confirm |
| SUPERSEDED or LANDED | `H117/stage` | LANDED (2 parts, 04:03 / 04:06) |
| SUPERSEDED or LANDED | `H123/stage` | LANDED 13:08 |
| SUPERSEDED or LANDED | `H125/stage-h125` | part A LANDED 13:03 |
| SUPERSEDED or LANDED | `H115/stage-H115` | LANDED (H118 text) |
| SUPERSEDED or LANDED | `H105/stage3-cas-outage` | changeset A APPLIED manually |
| SUPERSEDED or LANDED | `H113/stage-H113` | superseded by H122 (not ready) |
| SUPERSEDED or LANDED | `H146/stage-offload` | superseded by H159/stage-1 (land this instead) |
| SUPERSEDED or LANDED | `H160/stage-cooldown` | superseded by H167/stage-admission |
| SUPERSEDED or LANDED | `H134/stage-1a..1d` | duplicated by H146/stage-1a..1d (identical bases) |
| SUPERSEDED or LANDED | `H138/stage-1` | carried over unchanged into H144/stage-1 |
| SUPERSEDED or LANDED | `H139/stage-1, H139/stage-2` | carried over into H147/stage-1 and stage-2 |
| SUPERSEDED or LANDED | `H141 and H132` | see above |
| SUPERSEDED or LANDED | `H145/stage-4 (superseded copy)` | redone as H158/stage-1 |
| SUPERSEDED or LANDED | `H147/stage-3` | superseded by H157/stage-1 and stage-2 |
| SUPERSEDED or LANDED | `H147/stage-2` | fixture part superseded by H157/stage-2; hold until H147 is restaged |
| SUPERSEDED or LANDED | `H148/stage-2` | superseded by H162/stage-1 |
| SUPERSEDED or LANDED | `H148/stage-3` | superseded by H162/stage-2 |
| SUPERSEDED or LANDED | `H152/stage-1` | superseded by H163/stage-1 |
| SUPERSEDED or LANDED | `H153/stage-1..4` | re-based as H164/stage-1..4 |
| SUPERSEDED or LANDED | `H135/stage-1..3` | lane retired to H148 (component-pass stub); hold |
| SUPERSEDED or LANDED | `H137/stage-1..4` | lane retired to H143; H143 does not list these; hold |
| SUPERSEDED or LANDED | `H89/stage9, stageC, stageT, stageT2, stageU` | 11/27 round, superseded by later round; not queued |
| SUPERSEDED or LANDED | `H89/stageR` | LANDED (20:01 11/27) |
| SUPERSEDED or LANDED | `H98 T/scripts tree` | superseded by H107/stage-H98 |
| SUPERSEDED or LANDED | `H87 stage-pay/stage-fix/stage-ctl` | mentioned only; no stage dir located; not queued |
| SUPERSEDED or LANDED | `H133/proof-sweep` | proof folder, not a stage |
| SUPERSEDED or LANDED | `H110 live edits` | applied directly to live (outage), no stage |
| SUPERSEDED or LANDED | `H80/H82/H84/H85` | landed per their results (patch-only leftovers not queued) |
| SUPERSEDED or LANDED | `H103 / H108 and others` | see individual rows above |

Held stages by name: H116 stage-H116b, H119 stage-H119-gated, H160 stage-worker, H164 stage-5, H136 stage-1, H145 stage-4, H128 stage-H128-tests.

Wait for H172 means the offload stack (H159 s1, H167, H165, H146 collect, H160 compaction and typecheck, H159 s2 and s3) is re-integrated into `SP/H172/s*`; none of these is batched here.

## 3. Overlapping pairs (shared relative paths)

61 pairs among live and wait-H172 candidates. Pairs in different batches are fine, since the later one lands after the earlier one. Pairs with a wait-H172 member must be re-checked after the H172 re-integration.

| stage A | stage B | shared files | shared paths (last two segments) |
|---|---|---|---|
| `H124/stage-C` | `H169/stage` | 4 | 🚉️land/🔣️.json; 🔬️gates/🟦️.ts; 🧪️tests/🟦️.ts; 🧬️schema/🔣️.json |
| `H124/stage-C` | `H106/stage` | 1 | 🧪️tests/🟦️.ts |
| `H124/stage-C` | `H148/stage-4` | 1 | 🔬️gates/🟦️.ts |
| `H131/stage-H112` | `H124/stage-B` | 5 | 🌐️host/🟨️.mjs; 🧯️failure/🟨️.d.mts; 🛰️plan/🟨️.d.mts; 🧬️schema/🔣️.json ... |
| `H131/stage-H112` | `H156/stage` | 3 | 🌐️host/🟨️.d.mts; 🌐️host/🟨️.mjs; 🧬️schema/🔣️.json |
| `H131/stage-H112` | `H161/stage-1` | 1 | 🧬️schema/🔣️.json |
| `H131/stage-H112` | `H127/stage` | 1 | 🧬️schema/🔣️.json |
| `H131/stage-H112` | `H100/stage-H100` | 1 | 🧬️schema/🔣️.json |
| `H131/stage-H112` | `H164/stage-6` | 1 | 🛰️plan/🟦️.ts |
| `H151/stage` | `H162/stage-1` | 1 | 📏️file-budgets/🔣️.json |
| `H124/stage-B` | `H169/stage` | 2 | ⌨️command/🟦️.ts; 🧭️flow/🟦️.ts |
| `H124/stage-B` | `H109/stage-H109` | 4 | 🚢️fleet-status/🟦️.ts; 🧪️tests/🐍️.py; 🧪️tests/🟦️.ts; 🧬️schema/🔣️.json |
| `H124/stage-B` | `H156/stage` | 2 | 🌐️host/🟨️.mjs; 🧬️schema/🔣️.json |
| `H124/stage-B` | `H106/stage` | 1 | 🧭️flow/🟦️.ts |
| `H124/stage-B` | `H100/stage-H100` | 4 | 📋️contract/🟦️.ts; 🔎️probes/🟦️.ts; 🩺️doctor/🟦️.ts; 🧬️schema/🔣️.json |
| `H124/stage-B` | `H144/stage-2` | 1 | 🔎️probes/🟦️.ts |
| `H124/stage-B` | `H164/stage-6` | 1 | 🛰️plan/🟦️.ts |
| `H124/stage-B` | `H159/stage-2` | 1 | 🔎️probes/🟦️.ts |
| `H124/stage-B` | `H167/stage-admission` | 2 | 🚢️fleet-status/🟦️.ts; 🧬️schema/🔣️.json |
| `H169/stage` | `H91/stage` | 2 | ⚙️operations/🔣️catalog.json; 📖️help/🔣️.json |
| `H169/stage` | `H106/stage` | 2 | 🧪️tests/🟦️.ts; 🧭️flow/🟦️.ts |
| `H169/stage` | `H100/stage-H100` | 1 | ⚙️operations/🔣️catalog.json |
| `H169/stage` | `H148/stage-4` | 1 | 🔬️gates/🟦️.ts |
| `H169/stage` | `H165/stage` | 1 | ⚙️operations/🔣️catalog.json |
| `H109/stage-H109` | `H94/stage-H94` | 1 | 🧷️sidecars/🟦️.ts |
| `H109/stage-H109` | `H167/stage-admission` | 2 | 🚢️fleet-status/🟦️.ts; 🧬️schema/🔣️.json |
| `H140/stage` | `H133/stage-sweep` | 1 | 🛰️sidecar/🟦️.ts |
| `H140/stage` | `H94/stage-H94` | 1 | 🛰️sidecar/🟦️.ts |
| `H140/stage` | `H91/stage` | 2 | 🚦️ready/🟦️.ts; 🧬️schema/🔣️.json |
| `H133/stage-sweep` | `H94/stage-H94` | 1 | 🛰️sidecar/🟦️.ts |
| `H133/stage-sweep` | `H148/stage-4` | 1 | 👷️agent/🟦️.ts |
| `H161/stage-1` | `H127/stage` | 1 | 🧬️schema/🔣️.json |
| `H161/stage-1` | `H100/stage-H100` | 2 | 🔏️key/🟦️.ts; 🧬️schema/🔣️.json |
| `H170/stage` | `H100/stage-H100` | 1 | 💾️store/🟦️.ts |
| `H170/stage` | `H164/stage-1` | 1 | 🏗️build/🔣️policy.json |
| `H170/stage` | `H167/stage-admission` | 1 | 🏗️build/🔣️policy.json |
| `H127/stage` | `H100/stage-H100` | 2 | 🏛️seal/🟦️.ts; 🧬️schema/🔣️.json |
| `H91/stage` | `H100/stage-H100` | 5 | ⚙️operations/🔣️catalog.json; 🗂️suites/🔣️.json; ⌨️command/🟦️.ts; 🖼️assets/🏗️build-surface.json ... |
| `H91/stage` | `H165/stage` | 1 | ⚙️operations/🔣️catalog.json |
| `H103/s2` | `H144/stage-2` | 1 | 🧪️tests/🟦️.ts |
| `H100/stage-H100` | `H158/stage-5` | 1 | 🗂️suites/🔣️.json |
| `H100/stage-H100` | `H165/stage` | 1 | ⚙️operations/🔣️catalog.json |
| `H116/stage-H116` | `H154/stage-2` | 1 | 🧪️tests/🟦️.ts |
| `H119/stage-H119-clean` | `H166/stage-3` | 1 | 🔹️buildmicrocommitmetrics-merges-uloc-git/🟦️.ts |
| `H128/stage-H128` | `H159/stage-1` | 6 | 👷️worker/🟦️.ts; 📐️policy/🟦️.ts; 🔌️client/🟦️.ts; 🧪️tests/🟦️.ts ... |
| `H128/stage-H128` | `H167/stage-worker` | 2 | 👷️worker/🟦️.ts; 🧪️tests/🟦️.ts |
| `H128/stage-H128` | `H165/stage` | 1 | 👷️worker/🟦️.ts |
| `H145/stage-3` | `H146/stage-1b` | 1 | 🪣️chunks/🟦️.ts |
| `H148/stage-4` | `H159/stage-1` | 1 | 🌐️remote/🟦️.ts |
| `H144/stage-1` | `H146/stage-1a` | 2 | 🧩️images/🟦️.ts; 🎯️product/🟦️.ts |
| `H144/stage-2` | `H159/stage-2` | 1 | 🔎️probes/🟦️.ts |
| `H152/stage-3` | `H163/stage-2` | 1 | 🧫️private-repository/🟦️.ts |
| `H157/stage-1` | `H162/stage-2` | 1 | ♻️reset/🟦️.ts |
| `H158/stage-3` | `H164/stage-1` | 1 | nx.json |
| `H164/stage-1` | `H167/stage-admission` | 1 | 🏗️build/🔣️policy.json |
| `H146/stage-1a` | `H146/stage-collect` | 1 | 🌊️volume-floor/🟦️.ts |
| `H146/stage-1a` | `H160/stage-compaction` | 1 | 🔁️replica/🟦️.ts |
| `H163/stage-1` | `H163/stage-2` | 1 | 🧪️tests/🟦️.ts |
| `H159/stage-1` | `H167/stage-worker` | 4 | 👷️worker/🟦️.ts; 👷️worker/🟦️.ts; 🌐️scheduler/🟦️.ts; 🧪️tests/🟦️.ts |
| `H159/stage-1` | `H165/stage` | 2 | 👷️worker/🟦️.ts; 👷️worker/🟦️.ts |
| `H167/stage-worker` | `H165/stage` | 2 | 👷️worker/🟦️.ts; 👷️worker/🟦️.ts |

## 4. Stage directories missing or without stage.json

- Missing directories among live candidates: none
- Without `stage.json` (file list from directory walk or patch headers): `H87 heal` (patch file (no stage.json)), `H161/stage-1` (NO stage.json (walked dir)), `H99/landing.patch` (patch file (no stage.json)), `H105/stage4-uploader-spill` (tree dir (no stage.json))
- Patch-only candidates (no stage directory): `H87 heal` (T/…/H87/stage-heal.patch), `H99/landing.patch` (T/…/H99/landing.patch).
- Result-named stages with no staged directory: H125 part B (not staged), H78 (script only), H82 f5 (patch only), H140 m04/m13 cleanup (operational).
- Not yet written: result files for H171, H172 and H173 (H173 supersedes H170 once it exists).
- Count mismatches between the result text and the stage files: H163 stage-1 (result: 9 files + 1 deletion, tree: 15 files); check before landing.

