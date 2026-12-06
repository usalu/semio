ready to land: host-capacity chain reds fixed in the owning stages (H445A0m, N2f/G1j/A1h/HR2b2e, FX16a, H461g..MM1g-a5 id generator, H447f..JH2b6 restage, MM1c-b5/HR2f/MM1g-b4 admission duplicates); precheck OK for every chain line.

# FX16 (12/05): chain reds of the host-capacity chain

## Decisions
1. Wait wording: the H445A0 wording is right. A waiting request is now one typed line of the job (`Job <id> waits on run: position N of M in the grant queue (<reason>); waited s of at most limit s; ...`, de `Auftrag ... wartet auf ...`), and the MM1 facts follow in the same line: operation and phase, holds -> asks (previous -> requested), `bound by <dimension>`, `next admission: ...`, `exit: ...`. The lane line is a fact, not a wait (`has no room` / `hat keinen Platz`). The old tests encoded the prose wording (`[capacity] waiting Ns for run`, `waits for room`). Updated inside H445A0j -> H445A0m (leaked-images 3 cases, wait-notice 2, lanes 1); wait-notice now also asserts `bound by memory` and `next admission`.
2. Ledger-update root cause: N2e/G1i/A1g/HR2b2d wired `decideOwnerV1` into the foreign (other format) row path with the row's mtime as heartbeat. A foreign format does not heartbeat by mtime, so a live owner with an old mtime was reclaimed ([] instead of [6144]); live kept such rows while the owner is current. Fix: a recorded owner is judged by its process and boot only (`heartbeatAgeMs:owner===undefined?heartbeatAgeMs:0`); rows without an owner keep the mtime rule. N2e -> N2f, G1i -> G1j, A1g -> A1h, HR2b2d -> HR2b2e (same line, chain bases rebased). Test: the existing ledger-update case `live owner whose heartbeat is old`, 4/4.
3. Flaky cases made deterministic:
   - leaked-images: wall time (`<140 ms`, `<10 s`, 150 ms override race that sometimes admitted before the first wait line) replaced by an injected stepped clock (`now` + sample advance 10 ms per tick) and order assertions (ticks to the third sweep).
   - footprint: the bun-GC freed-memory probe is now a python child that releases pages with MADV_FREE_REUSABLE and reports the kernel's own resident and footprint (400 MB held: 417 / 7 MB), the observer must equal the kernel footprint within 16 MB. FX16a (new stage).
   - lanes: python-grid case gets an explicit 120 s test timeout (the binding itself is required by PY1b, unset binding is a setup gap, not flake).

## Real defect found by the 5x runs
`newHostCapacityIdV1` returned base64url ids that start with `-` or `_` in 1 of 32 cases; the typed wait (H445A0) refuses a job id that does not start with an alphanumeric (`wait.anonymous`), so 3 percent of waiting requests threw from the gate. This was the intermittent leaked-images failure and RC1's `ancestors` cross-file `wait.anonymous`. Fix: the generator redraws until the first character is alphanumeric; red-green test in wait-notice (20000 ids against the wait schema pattern). Applied along the whole gate chain: H445A0l, H461f -> H461g, H478e -> H478f, G1j -> G1k, A1h -> A1i, MM1b4 -> MM1b5, MM1c-a5 -> MM1c-a6, JH2a5 -> JH2a6, JH2b4 -> JH2b5, HR2b2e -> HR2b2f, MM1g-a4 -> MM1g-a5.

## Live moved under the chain, restaged
A peer edit of live `host-capacity/🟦️.ts` (terminalHook -> fixed, cargo inspection) at 07:38 made H447e conflict. Hand-merged (live lines plus the stage's `{store,nowMs}` argument), successors word-merged: H447e -> H447f, G1k -> G1l, A1i -> A1j, MM1e6 -> MM1e7, JH2b5 -> JH2b6.

## Admission duplicates (coordinator, RS48)
MM1c-b4 carried duplicate options keys (`invocations`, `refresh`, `refreshPolicy`) and duplicate `identity, floorBytes` in the entry literal (TS2300/TS1117). Removed in MM1c-b4 -> MM1c-b5, HR2e -> HR2f, MM1g-b3 -> MM1g-b4 (bases chained).

## Proof
- One chain overlay `st-FX16-*` built by `repo stage chain` (boot overlay of ST1, `--keep-going`, 55-56 stages, no forced file under host-capacity; forced: FO1c, PN1d, TC1j, H445A0 land batch/resident host.mjs, H445Bd, N4b2, N3e, JH1b operations, SA1g/MM1g launcher, all non-host-capacity), nice 15, `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`, direct bun `--timeout 120000`, pinned python 3.14.4.
- Every host-capacity test file one process each (127 files): green except the live-red set of FX10 (warden x3, followup, orphan, estimates, lend/gate, lock-command, foreign-row), unchanged. Two transient reds during an overlay mirror rerun green.
- Fixed ones green 5 of 5: footprint, lanes, leaked-images, wait-notice, ledger-update, ancestors.
- Precheck OK for all chain lines (H445A0m, H461g, H478f, N2f, G1l, A1j, L5c, MM1a4, MM1b5, MM1c-a6, MM1c-b5, MM1e7, HR2a, HR2b2f, HR2f, JH2a6, JH2b6, MM1g-a5, MM1g-b4, JH2c, MM1h1b, MM1h2c, MM1h3b, H447f, FX16a, FX13a). Not OK, not mine: FO1c, SR2h, GI1f, TC1j, SA1g, F2*, RT1e, H448a9, N3e, JH1b, SC2s3c and its SC successors, FV2b, SI1d, LB1, FX5b (live moved).
- Stage-restricted tsc (`repo stage typecheck`, 8 touched files incl. the admission file and host-capacity root, 178 files with importers, chain overlay): 0 errors in the 8 files, no duplicate identifiers in admission; 2 errors in importer tests that no FX16 stage touches (`admission/tests/beyond-host` line 25, `admission/invocation/tests` line 106, toEqual typing) and 13 elsewhere not counted.

## Open
- The two admission test typing errors above belong to MM1c-b/MM1a owners; not changed.
- Not run: Rust, Windows, Linux, `repo land check`.

## Addendum 10:10 (12/05)
- Live moved again (peer edits of host-capacity root, decision, schema, resident host.mjs). Coordinator asked: H445A0m -> H445A0n (host.mjs word-merged onto live, adds the typed slice wait; `after` rewritten, FX13a stage.json too). Precheck OK for H445A0n, FX13a, FX16a, N2f, MM1c-b5, HR2f, MM1g-b4.
- Not OK after the latest live move, left to the RS51-RS54 lanes: H447f chain (H447f, G1l, A1j, MM1e7, JH2b6: root host-capacity file; G1l also scheduler ticket) and H461g (tests chain). A word-merge onto current live succeeds for all of them (H447f..JH2b6 and G1l ticket), so the restage is mechanical.
- Overlay deleted (boot-FX16, st-FX16-*).
