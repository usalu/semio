# PC1: precheck queue simulation (12/06)

Cause, fix and test: see the end. Queue read from `🧰️scripts/H403/queue.txt` (305 lines), `conflicts_core.py` run for all entries; 125 entries are not OK. Lane = id letters prefix; the later stage (the entry listed) is the one to restage onto the earlier stage's content or to put `after` it. `live` = conflicts with live itself. A stage that fails is simulated with its own content, so later entries report conflicts against its intended tree (fix the earliest first).

## Conflicting entries by lane

F 10, MM 9, CM 9, N 6, SC 6, H 5, DG 4, AW 4, FX 4, FQ 4, RR 3, HR 3, SH 3, SK 3, SN 3, RX 2, FS 2, CB 2, CL 2, TY 2, A 2, PS 2, J 2, FV 2, JH 2, FF 2, RC 2, GVF 1, OPS 1, GI 1, BS 1, IN 1, GT 1, FO 1, TR 1, ST 1, LT 1, CS 1, WM 1, SL 1, PN 1, G 1, D 1, SA 1, FR 1, WS 1, TT 1, L 1, RM 1, TU 1, WD 1, GS 1

## Entries (queue position, later stage, conflicts)

| pos | stage (lane) | against: files |
|---|---|---|
| 14 | RX1e (RX) | live: 🛰️remote (conflict) |
| 18 | GVF1c (GVF) | TG6: 🔬️gates (chain-conflict) |
| 22 | OPS1e (OPS) | RC1i: 🗄️cache (chain-conflict) |
| 25 | DG1d (DG) | live: 📸️snapshot (conflict), 🧹️orphans (conflict) |
| 27 | DG1f (DG) | live: 🏠️machine-state (conflict), 🧬️schema (conflict) |
| 32 | AW1a (AW) | GVF1c: 🧪️tests (chain-no-base), 🧬️schema (chain-no-base), 🧺️batch (chain-no-base) |
| 37 | GI1k (GI) | live: 📒️baseline (conflict) |
| 39 | BS1d (BS) | GI1k: 🔬️gates (chain-conflict); LB1e: 🧬️schema (chain-conflict), 🧺️batch (chain-conflict) |
| 40 | IN1d (IN) | BS1d: 🔬️gates (chain-conflict), 🧬️schema (chain-conflict), 🧺️batch (chain-conflict) |
| 41 | GT1d (GT) | IN1d: 🚦️gate (chain-conflict), 🔬️gates (chain-conflict), 🧬️schema (chain-conflict) |
| 42 | FO1e (FO) | TC1q: 🧪️tests (chain-conflict), 🧬️schema (chain-conflict) |
| 46 | FS1b (FS) | LB1e: 🪟️overlay (chain-conflict) |
| 48 | TR1a2 (TR) | GT1d: 🧬️schema (chain-conflict); IN1d: 🧺️batch (chain-conflict) |
| 52 | N5f (N) | FO1e: 🚀️offload (chain-conflict); RC1b: 📡️client (chain-conflict) |
| 57 | H445A0q (H) | TC1p: 🌐️host (chain-conflict); RX1e: 🛰️remote (chain-conflict); TR1a2: 🧺️batch (chain-conflict) |
| 58 | H445A1f (H) | live: 📖️texts (live-gone), ⏳️wait (live-gone), 🧬️schema (live-gone); EH1a: 🚒️edit-health (chain-conflict); H445A0q: 🧬️schema (chain-conflict) |
| 59 | H445Be (H) | live: 🚫️prose-waits (live-gone), 🚫️prose-waits (live-gone); H440j: 🐞️probes (chain-conflict); RC1i: 🛰️sidecar (chain-conflict) |
| 60 | H448a12 (H) | H445A0q: 🔬️gates (chain-conflict) |
| 63 | ST1 (ST) | JH1e: 📖️help (chain-conflict) |
| 64 | LT2d (LT) | SI1g: 🚪️door (chain-conflict), 🚪️door (chain-conflict) |
| 66 | FX9d (FX) | H445A0q: 🎟️admission (chain-conflict); FX7: 🚦️startup (chain-conflict) |
| 67 | FX15b (FX) | FX9d: 🚦️startup (chain-conflict); FX7: 🚦️startup (chain-conflict) |
| 68 | FS2e (FS) | LT2d: 🧪️tests (chain-conflict); N5f: 🚀️offload (chain-conflict); RC1h: 🧹️collector (chain-conflict) |
| 69 | CS1b (CS) | FS2e: 🧹️collector (chain-conflict); CH1a: 📸️snapshot (chain-conflict); DG1d: 🧹️orphans (chain-conflict) |
| 72 | FX18h (FX) | GI1k: 📒️baseline (chain-conflict) |
| 73 | CB1c (CB) | FS2e: 🖥️server (chain-conflict), 🗄️content (chain-conflict); RC1a: 🧪️tests (chain-conflict) |
| 74 | WM1b (WM) | H445A0q: 🚉️land (chain-conflict), 🧭️flow (chain-conflict), 🧺️batch (chain-conflict) |
| 75 | CB2b (CB) | CB1c: 🖥️server (chain-conflict), 🧪️tests (chain-conflict); RC1a: 🔐️sealed (chain-conflict); N5f: 📡️client (chain-conflict); RC1b: 🚦️busy (chain-add-add) |
| 76 | SL1b (SL) | HR2ab: 🛰️sidecar (chain-conflict) |
| 79 | CL2c (CL) | CL1b: 📥️invocation (chain-conflict) |
| 80 | PN1d (PN) | CB1c: 🔌️client (chain-conflict) |
| 82 | TY1i (TY) | TG5: 🛂️capacity (chain-conflict), 🧪️tests (chain-conflict); ST1: 📖️help (chain-conflict) |
| 83 | TY2h (TY) | H448a12: 🔁️recheck (chain-conflict) |
| 90 | H469d (H) | TY2h: 🔬️gates (chain-conflict); WM1b: 🧬️schema (chain-conflict) |
| 92 | N6c (N) | N5f: 🚀️offload (chain-conflict) |
| 93 | G1o (G) | live: 🫀️liveness-wiring (live-gone), 🪢️fifo-wait (live-gone), 🐍️oracle (live-gone), 🧪️tests (live-gone), 🧬️schema (live-gone), 🐍️oracle (live-gone), 🧪️tests (live-gone), 🗓️scheduler (no-base), 🫀️owner-liveness (live-gone) |
| 95 | N7h (N) | SR2k: 💾️storage (chain-conflict), 🧪️tests (chain-conflict) |
| 96 | D1 (D) | live: 🦀️cargo (conflict), 🏃️process (conflict); SI1g: 🚦️gate (chain-conflict); FX18: 🗂️suites (chain-conflict) |
| 98 | N4b3 (N) | D1: 🦀️cargo (chain-conflict); live: 📒️verdict (live-gone), 📖️texts (live-gone), 🧪️tests (live-gone), 🎬️session (live-gone) |
| 99 | SA1j (SA) | RP1c: ⚙️operations (chain-conflict), 📖️help (chain-conflict); live: 🧭️scoping (conflict) |
| 100 | A1n (A) | G1o: 🫀️liveness-wiring (chain-conflict), 🪢️fifo-wait (chain-conflict), 🐍️oracle (chain-conflict), 🧪️tests (chain-conflict), 🧬️schema (chain-conflict), 🐍️oracle (chain-conflict), 🧪️tests (chain-conflict), 🗓️scheduler (chain-conflict), 🫀️owner-liveness (chain-conflict) |
| 101 | PS1a (PS) | A1n: ⚙️operations (chain-conflict), 📖️help (chain-conflict) |
| 103 | J1d (J) | H461j: 🧩️component-pass (chain-conflict); H445A0q: 🧵️job-slots (chain-conflict) |
| 105 | FR1e (FR) | H445A0q: 🌐️host (chain-conflict); N6c: 🚢️fleet-status (chain-conflict) |
| 106 | WS1f (WS) | CS1b: 📸️snapshot (chain-conflict) |
| 109 | F3k (F) | live: 🦀️rust (conflict), 🦀️rust (conflict), 🦀️rust (conflict), 🦀️rust (conflict), 🦀️rust (conflict), 🦀️rust (conflict), 🦀️rust (conflict), 🦀️rust (conflict), 🦀️rust (conflict), 🦀️rust (conflict), 🦀️rust (conflict), 🦀️rust (conflict), 🦀️rust (conflict), 🦀️rust (conflict), 🦀️rust (conflict), 🦀️rust (conflict), 🦀️rust (conflict), 🦀️rust (conflict), 🦀️rust (conflict) |
| 111 | F3b1b (F) | live: 📐️surface-lane (conflict); F3k: 🌎️hub (chain-conflict) |
| 112 | F3b2b (F) | live: 🖼️drawing-work (conflict); F3b1b: 🌎️hub (chain-conflict) |
| 113 | F3b3 (F) | F3b2b: 🌎️hub (chain-conflict) |
| 114 | F3b4b (F) | F3b3: 🌎️hub (chain-conflict) |
| 115 | F3b5 (F) | F3b4b: 🌎️hub (chain-conflict) |
| 116 | F3b6b (F) | F3b5: 🧹️fixture-sweep (chain-conflict), 🌎️hub (chain-conflict) |
| 117 | F3b7b (F) | live: 🧳️receiving (conflict), 🔐️string-and-hex-authorities (conflict), 🔡️path-and-token-cursor (conflict), 🗂️record-cursors (conflict); F3b6b: 🖨️raster (chain-conflict), 📕️xlsx (chain-conflict); F3b5: 📖️pdf (chain-conflict) |
| 119 | J2e (J) | J1d: 🧩️component-pass (chain-conflict), 🧵️job-slots (chain-conflict) |
| 121 | PS1d (PS) | US1c: 🗃️unit-cache (chain-conflict); N4b3: 🚪️launch (chain-no-base) |
| 126 | TT1c (TT) | U6e: 🗂️suites (chain-conflict) |
| 128 | N2g (N) | A1n: 🫀️owner-liveness (chain-add-add) |
| 134 | L9e (L) | H445A0q: ⌨️command (chain-conflict) |
| 135 | A2g (A) | FX9d: 🎟️admission (chain-conflict) |
| 136 | F1a3 (F) | F3k: 🦀️rust (chain-conflict), 🦀️rust (chain-conflict), 🦀️rust (chain-conflict), 🦀️rust (chain-conflict), 🦀️rust (chain-conflict), 🦀️rust (chain-conflict), 🦀️rust (chain-conflict), 🦀️rust (chain-conflict), 🦀️rust (chain-conflict), 🦀️rust (chain-conflict), 🦀️rust (chain-conflict), 🦀️rust (chain-conflict), 🦀️rust (chain-conflict), 🦀️rust (chain-conflict), 🦀️rust (chain-conflict), 🦀️rust (chain-conflict), 🦀️rust (chain-conflict) |
| 137 | N3h (N) | A1Rg: 🖼️assets (chain-conflict); PS1a: ⚙️operations (chain-conflict), 📖️help (chain-conflict); SA1j: 🧭️scoping (chain-conflict); JH1e: 🛗️requires (chain-conflict); LT2d: 🧬️schema (chain-conflict) |
| 139 | MM1a7 (MM) | A2g: 🎟️admission (chain-no-base) |
| 144 | MM2a3 (MM) | A2g: 🎟️admission (chain-conflict); live: 🪪️invocation (live-gone), 🧪️tests (live-gone), 🔁️broker (live-gone), 🧪️tests (live-gone), 🧪️tests (live-gone), 🧬️schema (live-gone) |
| 145 | MM2b3 (MM) | A2g: 🏗️artifact (chain-conflict); MM2a3: 🪪️invocation (chain-conflict), 🔁️broker (chain-conflict), 🧪️tests (chain-conflict); J2e: 🧩️component-pass (chain-conflict) |
| 146 | MM2c4 (MM) | MM2a3: 🎟️admission (chain-conflict); MM2b3: 🧪️tests (chain-conflict), 🧩️component-pass (chain-conflict) |
| 150 | RR1b (RR) | live: 🕸️wasm-build (conflict), 🔣️policy (conflict) |
| 151 | RR2c (RR) | RR1b: 🕸️wasm-build (chain-conflict) |
| 152 | SC2s1b (SC) | H476d: 📥️load (chain-conflict) |
| 154 | SC2s3f (SC) | SC1s2g: 📸️snapshot (chain-conflict) |
| 160 | MM1e10 (MM) | MM1a7: 🎟️admission (chain-conflict) |
| 162 | MM1c-b7 (MM) | MM1e10: 🎟️admission (chain-conflict) |
| 163 | FV2a3 (FV) | live: ⌨️command (conflict), 🧪️tests (conflict) |
| 164 | FV2b3 (FV) | PN1d: 🔌️client (chain-conflict) |
| 171 | SC3s2f (SC) | SC2s3f: 📸️snapshot (chain-conflict) |
| 172 | SC3s3d (SC) | FX9d: 🏃️main (chain-conflict) |
| 173 | HR2b2j (HR) | MM1c-a10: 📏️decision (chain-conflict), 🎫️gate (chain-no-base); MM1d4: ⌨️command (chain-no-base) |
| 175 | HR2b4f (HR) | N2g: 🗓️scheduler (chain-no-base); A1n: 🧪️tests (chain-no-base); HR2b2j: 📏️decision (chain-conflict) |
| 176 | HR2h (HR) | MM1c-b7: 🎟️admission (chain-conflict) |
| 177 | JH2a8 (JH) | live: 🎛️owned-execution (conflict), 🛰️supervisor (live-gone), 🎫️job (live-gone), 🧪️tests (live-gone), 🛰️cross-process (live-gone), 🧪️tests (live-gone), 🧫️fixtures (live-gone), 🧬️schema (live-gone), 🎬️step (live-gone), ⌨️command (live-gone); FX15b: 🚦️startup (chain-conflict) |
| 178 | JH2b10 (JH) | HR2b4f: 📏️decision (chain-conflict); HR2b2j: ⌨️command (chain-conflict); A1n: 🗓️scheduler (chain-conflict) |
| 181 | FX1a2 (FX) | TC1q: 🧭️replica (chain-conflict) |
| 184 | MM1g-a9 (MM) | HR2b2j: 🎫️gate (chain-conflict); HR2b4f: 📏️decision (chain-conflict); JH2b10: 🧬️schema (chain-conflict) |
| 185 | MM1g-b6 (MM) | HR2h: 🎟️admission (chain-conflict); MM2b3: 🏗️artifact (chain-conflict) |
| 187 | SC4s1e (SC) | SC3s2f: 📸️snapshot (chain-conflict) |
| 191 | MM1h1e (MM) | N2g: 🐍️oracle (chain-add-add), 🧪️tests (chain-add-add) |
| 194 | RR4e (RR) | MM2c4: 🧩️component-pass (chain-conflict) |
| 196 | SC5s2e (SC) | SC4s1e: 📸️snapshot (chain-conflict) |
| 215 | RM1k (RM) | RT1h: 🚀️entrypoint (chain-conflict), 🔌️mcp-verb (chain-conflict) |
| 220 | CL4a3 (CL) | live: 🏠️machine-state (conflict) |
| 223 | SH1a (SH) | DG1f: 🏠️machine-state (chain-conflict), 🧬️schema (chain-conflict); CH1a: 🚪️door (chain-conflict) |
| 226 | FQ1a2 (FQ) | FX1a2: 🧭️replica (chain-conflict); FV2b3: 🔌️client (chain-conflict); FV1b: 👷️worker (chain-conflict) |
| 227 | FQ1b2 (FQ) | live: 📜️action (conflict); FQ1a2: 🔌️client (chain-conflict); N6c: 🚀️offload (chain-conflict) |
| 232 | TU1c (TU) | CL4c2: ⚡️caching (chain-conflict) |
| 233 | SH1b (SH) | live: 📦️workspace-namespace (conflict) |
| 234 | SH1e (SH) | SH1a: 🏠️machine-state (chain-conflict), 🧬️schema (chain-conflict); SH1b: 🚀️launcher (chain-conflict) |
| 237 | FF1a (FF) | SC3s3d: ⚙️operations (chain-conflict), 🏃️main (chain-conflict) |
| 238 | FF1c (FF) | LT2d: 🚪️door (chain-conflict) |
| 240 | CM1c2 (CM) | JH2b10: 🌡️host-capacity (chain-conflict) |
| 241 | CM1d (CM) | MM2b3: 🪪️invocation (chain-conflict) |
| 242 | CM1e2 (CM) | MM1g-b6: 🎟️admission (chain-conflict) |
| 243 | DG2b (DG) | DG1f: ⌨️command (chain-conflict) |
| 248 | WD2d (WD) | R8g: ⌨️command (chain-conflict), ⏱️tick (chain-conflict); JH2b10: 💾️store (chain-conflict) |
| 249 | FQ2a (FQ) | FQ1a2: 👷️worker (chain-conflict) |
| 251 | FQ2c2 (FQ) | FQ1b2: 🔌️client (chain-conflict); live: 🔌️client (conflict) |
| 252 | F1a2 (F) | F3k: 🦀️rust (chain-conflict), 🦀️rust (chain-conflict); live: 🎯️dispatch-action (conflict), 🧬️component (conflict) |
| 253 | SK1a (SK) | FQ2b: 🔬️test-file (chain-conflict) |
| 254 | SK1b (SK) | H445A0q: ⏳️gate-queue (chain-conflict) |
| 259 | CM2a2 (CM) | MM1g-a9: 🎫️gate (chain-conflict), 📏️decision (chain-conflict) |
| 260 | SK1c (SK) | FV2a3: ⌨️command (chain-conflict), 🧪️tests (chain-conflict); SK1a: 🔬️test-file (chain-conflict) |
| 262 | SN1a (SN) | SC1s2g: 📸️snapshot (chain-no-base), 🧬️schema (chain-no-base); SC5s2e: 📸️snapshot (chain-no-base) |
| 266 | RX1b (RX) | FQ1b2: 🚀️offload (chain-conflict) |
| 273 | CM2g (CM) | SK1e: 🔁️loop (chain-conflict) |
| 275 | CM4d (CM) | CM2a2: 🎫️gate (chain-conflict), 📏️decision (chain-conflict); MM1g-a9: 🧬️schema (chain-conflict); CM1c2: 🌡️host-capacity (chain-no-base); H448a12: 🚉️land (chain-no-base) |
| 279 | SN1b (SN) | FS1b: 🪟️overlay (chain-no-base) |
| 280 | AW1b (AW) | WM1b: 🚉️land (chain-conflict); AW1a: 🧪️tests (chain-conflict) |
| 281 | AW1c (AW) | SN1a: 📸️snapshot (chain-no-base), 🧬️schema (chain-no-base), ⏩️advance (chain-conflict) |
| 282 | AW1d (AW) | L9e: ⌨️command (chain-no-base), 📖️texts (chain-no-base) |
| 283 | RC1e (RC) | CB2b: 🔐️sealed (chain-conflict) |
| 284 | RC1f (RC) | CB2b: 🖥️server (chain-conflict) |
| 285 | CM2i (CM) | HR2b4f: 🗓️scheduler (chain-conflict); WD2d: ⏱️tick (chain-conflict) |
| 287 | GS1b (GS) | SC2s1b: 📥️load (chain-conflict); N7g: 🔌️load (chain-conflict) |
| 288 | DG4a (DG) | N4b3: 🧩️image (chain-conflict), 🧵️lane (chain-conflict); CM1e2: 🚪️launcher (chain-conflict) |
| 291 | CM4e (CM) | SK1e: 🧰️scripts (chain-no-base); M1b: 🏊️pool (chain-no-base); N7h: 🏊️project-farm (chain-no-base) |
| 299 | CM2n (CM) | CM4d: 🌡️host-capacity (chain-conflict) |
| 301 | SN1d (SN) | SN1b: 🪟️overlay (chain-no-base) |

## Cause

The old `conflicts_core.py` judged each stage's base only against live and, through `sim`, only against stages in its declared `after` ancestry. Two stages without an `after` edge between them that edit the same file were each compared with live alone, so each passed. Worse, when a stage's base hash equalled the live hash the file was skipped (`lh==h: continue`) without looking at earlier queued stages, which is exactly RC1a (based on live) vs CB1c/CB2b (also based on live). Add/add of a file absent from live was never compared between stages.

## Fix

`conflicts_core.py` now simulates the queue in landing order (in-flight stages first): `cur[file]` holds the content after live and every earlier stage, `own[file]` its last writer; each stage's file is three-way merged (`merge_refined`, base from the stage's `base/` or the predecessor's tree) onto `cur`. Reports: `chain-conflict:<file>@<earlier-id>`, `chain-add-add:<file>@<earlier-id>`, `chain-no-base`, plus the old live-only reasons. A file that cannot merge enters as the stage intends it, so a successor built on it reports `chain-conflict@<failed-id>` and a later stage that clashes with it is reported too. Costs: refined_merge now interns each side over a private copy of the base table and memoises `hunks_of` by id-content, and merge results persist in `🗑️generated/precheck-cache/merges.pkl`; the whole 400 entry queue takes 12 s CPU (about 60 s wall under fleet load, 388 s profiled cold before the cache). Backups: `conflicts_core.before-queue-sim.py`, `refined_merge.before-queue-sim.py`.

## Tests

`precheck/🧪️queue-fixture/run.sh`: regenerates three synthetic stages (A, B, C), expected `A OK`, `B chain-conflict:area@A`, `C chain-add-add:fresh@A`, and compares with a pure-Python independent oracle (`oracle.py`, per-line merge). The older `🧪️chain-fixture/run.sh` still passes (its cache TTL is now forced to 0).

## Soundness: refined merges after WM1b (12/06)

Reported: HR2b4f OK but its dependant CM2i `chain-conflict:🗓️scheduler@HR2b4f`. Reproduced on the real queue. Not a failed-parent mark: CM2i's base (1d540696) is not the tip (the tip, after HR2b4f, is 70594fa7 = HR2b4f's tree). CM2i's change (theirs, f5a14766: lines 235-237 of scheduler `🟦️.ts`) touches HR2b4f's insertion after line 237 (ours); `git merge-file` and the token merge both accept it, but a line merge treats touching hunks as a conflict, so `merge_refined` returns outcome `refined`. The core counts `refined` as a conflict while the land merges line-wise (`LAND_REFINED` false until WM1 is in the train log). WM1b (queue line 85, long before CM2i) brings `mergeRefinedV1` into the land's rebase, so by the time CM2i lands the land merges it refined: the simulation was wrong to keep the refusal after WM1b. Fix in `conflicts_core.py`: `brings_refined` flips `LAND_REFINED` once a stage in landing order carries a `🔀️merge/🟦️.ts` and a `🚉️land/🟦️.ts` naming `mergeRefinedV1` (inflight stages too); stages before it are still judged line-wise. Fixture `precheck/🧪️refined-fixture/run.sh` (P, Q, W): `P,Q` expects `Q chain-conflict:area@P`, `P,W,Q` expects `Q OK`; it failed before the fix (Q conflict in the second queue) and passes after; the other fixtures still pass.
Non-OK entries on the live queue: before 27 (328 lines at the time), after 18 (queue 328 lines). Cleared by the fix: GT1d, SA1j, CM1c2, CM1e2, FQ2a, FQ2c2, CM2g, CM2i, CM4m and others that were refined-only (the diff also shows MM2c4 replaced by CL4c2 from queue drift).

## Proof stage: files a stage adds without listing them (12/06)

FI2/SI1g proof lacked `📸️snapshot/🧷️origin/🟨️.mjs`: CH1a (and 24 other stages of 332) carry files in `tree/` that `stage.json` `bases` does not list (new files). The simulation only walked `bases`, so those files were neither in `cur` nor in the closure. Fix in `conflicts_core.py`: `fullbases` = `bases` plus every `tree/` file not listed (base null, so add/add and new-exists are judged for them as well); `--tip` default file list uses it too. The `--for` closure also tries `.mjs` and `.cjs` candidates (`.js`, `.cjs`, `.mjs` files are followed as import targets; static, dynamic `import("...")` and `require("...")` with literal paths) and the 512 cap is kept. Fixture (`precheck/🧪️queue-fixture`): stage A adds `lib/m.mjs`, `lib/n.js`, `lib/c.cjs` only in `tree/`; test `t.ts` of stage B reaches them by `import("./lib/m.mjs")` and `require("./lib/c.cjs")`; `proof.py` expects all three in the `--for` proof stage (it fails without the fix). Real queue: SI1g proof now holds `🧷️origin/🟨️.mjs` and its schema JSON; non-OK entries unchanged at 18 of 332.

## Land applies unlisted tree files (12/06)

`landChangesetV1` (`🚉️land/🟦️.ts` line 207) builds its entries from `[...new Set([...tree,...Object.keys(stage.bases),...deletes])]` and treats a tree file missing from `bases` as a new file (`base=stage.bases[path]??null`, written when `after!==null`). So `repo land` and `land batch` (which use the same changeset) apply every tree file; the 25 stages that carry unlisted files (CH1a 6, CH1b 1, FS1b 2, JH1e 8, H444d 8, CS1b 1, L5d 1, D1 7, N4b3 7, PS1a 1, IM1b 2, PB1b 8, IM2c 3, RT1h 5, TT1c 4, L9e 7, A2g 6, JH2a8 3, PF1a 10, PF1b 6, GS1a 11, GS1b 1, GS1d 5, GS1c 5, GS1e 1) land complete and no land change is needed. The precheck was the inconsistent part and is fixed (`fullbases`).

## Non-OK entries now (14 of the queue, 12/06)

Reasons: `chain-conflict:<file>@<earlier stage>` = the three-way merge onto that stage's content fails (restage the listed stage onto the earlier one, or put it `after` it); `chain-add-add` = both add the same new file with different content; `conflict` / `live-gone` = against live. Owner = lane prefix of the id; RS83 owns FO1e, BS1d, IN1d, TR1a2, FX15b, CL4b2 (FO1e, BS1d, IN1d and TR1a2 are OK now, FX15b and CL4b2 remain).

| stage (lane) | reasons |
|---|---|
| SI1g (SI) | ['chain-conflict:🧪️tests@FI2d'] |
| FX15b (FX) | ['chain-conflict:🚦️startup@FX7'] |
| D1 (D) | ['conflict:🦀️cargo'] |
| N4b3 (N) | ['chain-conflict:🦀️cargo@D1', 'chain-conflict:🏃️run@CL2c', 'live-gone:📒️verdict', 'live-gone:📖️texts', 'live-gone:🧪️tests', 'live-gone:🎬️session'] |
| F3b7b (F) | ['conflict:🛠️tool-machine'] |
| RT1h (RT) | ['chain-conflict:🚪️entrypoint@N3h'] |
| MM2a3 (MM) | ['chain-add-add:\U0001faaa️invocation@A2g', 'chain-add-add:🧪️tests@A2g', 'chain-add-add:🔁️broker@A2g', 'chain-add-add:🧪️tests@A2g', 'chain-add-add:🧪️tests@A2g', 'chain-add-add:🧬️schema@A2g'] |
| MM2b3 (MM) | ['chain-conflict:\U0001faaa️invocation@MM2a3', 'chain-conflict:🔁️broker@MM2a3', 'chain-conflict:🧪️tests@MM2a3'] |
| MM2c4 (MM) | ['chain-conflict:🧪️tests@MM2b3'] |
| JH2a8 (JH) | ['chain-add-add:🛰️supervisor@JH1e', 'chain-add-add:🎫️job@JH1e', 'chain-add-add:🧪️tests@JH1e', 'chain-add-add:🛰️cross-process@JH1e', 'chain-add-add:🧪️tests@JH1e', 'chain-add-add:🧫️fixtures@JH1e', 'chain-add-add:🧬️schema@JH1e', 'chain-add-add:🎬️step@D1', 'chain-add-add:⌨️command@JH1e'] |
| HR2b2j (HR) | ['chain-conflict:📏️decision@JH2b10'] |
| CL4b2 (CL) | ['chain-conflict:🚪️entrypoint@RT1h'] |
| CM1d (CM) | ['chain-conflict:\U0001faaa️invocation@MM2b3'] |
| CM4l (CM) | ['chain-conflict:📖️help@WD2e'] |
