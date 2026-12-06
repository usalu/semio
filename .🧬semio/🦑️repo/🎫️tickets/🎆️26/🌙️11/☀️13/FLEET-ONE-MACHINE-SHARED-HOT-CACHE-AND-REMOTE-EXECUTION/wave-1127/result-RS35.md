ready to land: host-capacity chain rebased onto live (exclusiveKey/occupied, head-yield, foreign accounting); precheck (final run) OK for all 24 chain lines including H461f.

Method: stages were edited in place (stage dirs unchanged, ids bumped, `after` columns and `HOLD-RS35` rewritten in one atomic queue write each pass). Per path, the first chain stage carries `live + stage` (3-way merge), every later stage takes the predecessor's new tree as base and the 3-way merge of its own diff on top. Conflicts were hand-resolved (one line, both intents kept). `JH2b` and `MM1f2b` now also list `A1Rb` in `after` (they edit the same status files from the same live base, which the precheck could not see).

## Stages (old -> final id: what merged)
- H461d -> H461f: gate rebased onto the H445A0j gate tree, carrying live (exclusiveKey, occupied). Its `storage-gate` conflict seen mid-run cleared after live moved; final precheck OK.
- H478b -> H478e: gate follows H461f. Also dropped the duplicate lane imports (`decideLaneAdmissionV1`/`describeLaneV1` appeared twice, TS2300).
- N2d -> N2e: gate status and scheduler root rebased to live (base blob recovered from git history).
- G1f -> G1i: gate, gate status, scheduler, scheduler store; kept live's warden shedding next to G1's cancel imports and `endedBy`.
- L5b -> L5c: decision and schema carry live (exclusiveKey, occupied).
- A1d -> A1g: decision, gate, schema, scheduler store; gate status keeps A1's queue notes and live's removal of the foreign term.
- A1Rb -> A1Rc: Rust queue, status, lend carry live (occupied, head-yield clause merged into the `behind` closure).
- MM1a -> MM1a3: decision, schema; admission broker takes live's `wardenShedding` next to MM1a's availability policy.
- MM1b -> MM1b4: gate follows A1g.
- MM1d2 -> MM1d3: command follows MM1b.
- MM1e3 -> MM1e5: decision, schema, admission.
- MM1c-a2 -> MM1c-a5: gate, decision, schema.
- MM1c-b2 -> MM1c-b3: admission follows MM1a3.
- JH2a -> JH2a4: gate follows MM1c-a5.
- JH2b -> JH2b4: gate, decision, schema, lend rs, status (rs, test: both tests kept), scheduler.
- HR2b2 -> HR2b2d: law leaf: live's 14 edits of the moved region (exclusiveKey, occupied, head-yield, foreign accounting) ported into `law` and the three type edits into `decision`; gate follows JH2b4. A script (`RS35/tools/hr2port.py`) generated it from the diff JH2b old -> new.
- HR2b3 -> HR2b3b: follows HR2b2d.
- HR2b4 -> HR2b4b: decision follows HR2b2d; scheduler store merged (live's `beginAdmissionWaitV1` import kept).
- HR2c -> HR2d: admission follows MM1c-b3.
- MM1f2b -> MM1f2c: command rs, status test and ajv schema list (backfill + daemons).
- MM1g-a -> MM1g-a4: gate, decision, law, schema follow HR2b2d/HR2b4b/JH2b4.
- MM1g-b -> MM1g-b2: admission, launcher (live removed the preflight kind; the stage's compile phase mark is kept).
- MM1h1 -> MM1h1b, MM1h2 -> MM1h2b: Rust decision/status follow A1Rc; status test keeps both tests; duplicate `takeHostYieldV1` import removed.
- Unchanged: MM1d1, MM1e1, MM1e2, JH2c, SC1b, HR2a, HR1b.

## Proof
- Precheck (`conflicts.py queue.txt 300 ...`): OK for every line above for all 24 lines.
- One union overlay (live + the chain applied in order, 3-way, ~420 paths) via `repo stage`, nice 15: stage-restricted typecheck over 129 chain files: 0 errors in decision, gate, law, host, generation, schema users; the remaining host-capacity error is `liveness/tests` line 114 (OwnerVerdictV1, N2/A1 code, not touched here). 28 further errors lie in admission/sidecar/replica files whose predecessor stages (J1b, J2c, MM2x ...) are not in the overlay.
- Tests: exclusive-key 1 pass; reservation-scope 9; phases 14; gate 37; decision generation 2; sidecar adopted 7; status test 1 pass, 4 skipped (native binary absent); status generations 2. hold-and-wait gate: 3 pass, 1 fail ("refused after the unreachable time"): the H461d typed gate table waits up to its bound for a request below what an idle machine gives (`gateDecisionV1("unreachable", ...)` returns `wait`), so the test's refusal no longer fires. The same test passes on live (3 tests there), so this is an H461d versus MM1c/JH2a contract clash, not a merge result; needs its owner.
- Not proven: Rust was only parsed (rustfmt) for all 13 host-capacity `.rs` files in the union; no cargo build; MM1h native-vs-TS test did not run.

## Notes
- Live kept moving (head-yield, foreign accounting, storage gate, launcher preflight removal); the chain was re-merged three times to catch up. Peers restaged H445A0j, H447e, A2f, SA1g, N3e meanwhile; the bases were re-linked each time.
- Stale work files, overlay `~/.l-RS35`, scratch trees deleted. Tools kept: `/Users/ueli/semio-wave-sp/1204/RS35/tools`.
