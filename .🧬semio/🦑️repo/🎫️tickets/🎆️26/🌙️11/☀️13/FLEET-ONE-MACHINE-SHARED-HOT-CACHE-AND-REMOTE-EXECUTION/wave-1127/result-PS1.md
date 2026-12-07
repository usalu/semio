ready to land: PS1a (queued after A1m; precheck OK; TS tests of the stage run pending a proof slot, see Proof). proof-slot.sh changes are live.

# PS1: proof-slot.sh fleet routing (12/06)

## Installed (T/🧰️scripts/proof-slot.sh, atomic mv, `proof-slot.sh --self-test` ok)
1. Land yield (coordinator request): local slots in use <= max(1, N - 2 * running lands), N=6; running lands = START minus END lines in T/🗑️generated/H403/train.log (H403/slots.sh rule). Checked before and after mkdir (rolls back when over cap). Holders already running are never killed. At 03:50 three lands ran, so the cap was 1 and 5 slots were held: new proofs wait until holders end.
2. Fleet routing: `repo test-file ...` started in the live checkout (no --local/--remote-only) runs first with `--remote-only` under a deadline (PROOF_FLEET_DEADLINE, 180 s). A verdict (pass, or a real failure without infrastructure text) is returned as is and prints `proof-slot: <lane> fleet rc=.. Ns`. A typed refusal (`no local run`, `infrastructure:`, no-idle-machine, queue-timeout) or the deadline falls back to a local slot, prints why, and pauses fleet routing for PROOF_FLEET_PAUSE (600 s) via `$S/fleet-down`. Local runs print `proof-slot: <lane> local slot <i>`. PROOF_NO_FLEET=1 disables.
3. Self-test covers: cap arithmetic (0..3 lands, END), stale slot pruning, a run, fleetable matrix, refusal -> 99 + pause, pass, real failure verdict, deadline.

## Measurements (live, 03:50-03:58, g1-server load 65-85)
| kind | command | result |
|---|---|---|
| (a) bun test, 1 file, live path | `repo test-file --remote-only --json <remote-operation ⌨️command test>` | 4 min 52 s wall, FAILED: `infrastructure: 14 Preparing the action failed: Content store answered 503 for cas/...` (RC1's cache 503). No local run by design. |
| (b) tsc, 1 file | `repo typecheck --json <policy 🟦️.ts>` | snapshot alone took 93.6 s (194341 files), then "asking the fleet for an idle worker"; no verdict at the time of writing (see tail in the scratchpad ps1-tc.txt). |
| (c) cargo check, 1 crate | `repo stage cargo` / `repo cargo` | local only; the remote catalogue has no cargo operation (`fleet run` operations: test-file, typecheck, graph, tools setup/verify, cache gc, leases status, fleet clean, doctor). The overlay gate kind `cargo` exists in checkout-test policy and is used only by land (🚉️land/🛰️remote, rust-change/gate). |
| stage overlay | `repo stage test|typecheck|cargo <stage>` | local overlay only (APFS clone). |

## Findings / blockers
- B1 (RC1): fleet bun test dies on cache 503 within minutes; any offer costs up to 5 min before fallback, hence the 180 s deadline and the 600 s pause.
- B2 (real, not staged): no generic "run this proof on a worker over a stage" path. The overlay carrier (`CheckoutTestOverlayV1`: entries + bytes keyed by sha256, gate typecheck|tests|cargo, shipped with a replica cut) exists but only `repo land` builds it (🚉️land/🛰️remote). Needed: `repo stage test|typecheck|cargo <stage> --remote` that converts the stage dir into overlay entries and calls `offloadCheckoutTestV1` with a `--remote-only` verdict, plus `repo typecheck --remote-only` (today default-remote silently falls back to local, outside a proof slot). Schema-first work for RX1/FQ3 neighbours; not duplicated here and not staged this lane (carrier is land-owned and RC1's 503 blocks any proof of it).
- Raw `bun test`/tsc/cargo in lanes' private overlays (the bulk of the 20 lanes' proofs) cannot be offloaded; only the land-yield cap helps them.


# Wave 2: PS1a, the stage overlay carrier (coordinator request, 04:00-04:45)

## What `repo land` already had (reused, not rewritten)
`landRemoteFleetV1` (🚉️land/🛰️remote) is the request builder: LandChangesetV1 entries (path, op, base digest, after digest) plus the bytes keyed by digest become the `overlay` of `offloadCheckoutTestV1`; the worker checks that its replica holds every base, builds the overlay and runs the gate; the replica cut travels with the request; blobs go through the content store by digest (only missing blobs upload). The worker (checkout-test/worker) already knew the gate kinds typecheck, tests and cargo (cargo = `cargo check` of the crates the manifests name, `family` for wasm); only the land port never sent cargo.

## PS1a (17 files, one part, `after` A1m CB1b H445A0q JH1e LT2c RP1c SA1j ST1 TY1i TY2h WM1b, queued behind A1m)
1. land port: `LandRemoteGateV1` gains `cargo` and `family`; one offload, verdict from the cargo exit code and tail (🚉️land/🛰️remote).
2. new module 🚉️land/🎭️stage-run/🛰️remote: schema-first policy (commands, path limit, test patterns, script extensions, en/de texts), pure planner `stageRemotePlanV1` (which gate, or why the run stays here: unsupported, no-changes, bad-path, single-crate, no-files, too-many) and `stageRemoteV1` (changeset of the stage via the land reader, the land port, typed `StageRemoteResultV1` with `ran: fleet|local`, local fallback, `--remote-only` = unverified, no local run, exit 3).
3. CLI: `repo stage test|typecheck|cargo <stage> --remote | --remote-only` (cargo: one crate by folder or Cargo.toml, `cargo check`); lock and chain refuse with `remote.command`. Catalogue, usage texts (en/de) and the help snapshots (stage, stage test/typecheck/cargo, typecheck, test-file rows) updated.
4. `repo typecheck --remote-only` (TS parser, command, texts en/de, Rust planner twin): no verified fleet result means refusal, exit 2, nothing runs here; combined with `--local` or `--declarations` it is refused (`option.conflict`).
5. Tests: JSON vectors (26 planner cases, 12 typecheck option cases), independent Python oracles (stage-remote planner, typecheck options; both agree with every vector, run offline), TS tests (schema, vectors, 800 seeded cases vs the oracle, port stubs for pass, fail, refusal, only, cancel, cargo single-crate and fallback, land cargo gate offload).

## Limits, honest
- The overlay is stage vs live. A stage whose bases are queue predecessors (the usual lane stage) carries bases the worker's replica does not hold, so the worker refuses (`base mismatch`) and the run falls back; carrying a chain (`--queue/--with` merged changeset) is the next slice.
- Remote cargo is `check` only; `cargo test` remote needs a worker operation (RX1/FQ3 territory).
- Fleet round trip is unproven: `repo test-file --remote-only` died at 4 min 52 s on the cache 503 (RC1), and `repo typecheck` of one file took 17 min 30 s wall at load 65-85 (93.6 s snapshot, offered to g1-m07, result `unreadable-result`, ran locally).

## Measurements
| what | wall | outcome |
|---|---|---|
| `repo test-file --remote-only` one file (live) | 4 min 52 s | fleet failure: Content store 503 |
| `repo typecheck` one file (live) | 17 min 30 s | offered to g1-m07, `unreadable-result`, local run; 7 unrelated errors in a neighbouring test file |
| proof slot wait for PS1a TS tests | > 60 min | cap max(1, 6 - 2 x lands) with 2-3 lands and 3-4 holders |

# PS1b: the merged chain as overlay (queued after PS1a, 4 files)
`stageRemoteV1` now takes the changeset from `stageChainComposeV1` (the ST1 composer: stage plus queued predecessors applied in landing order onto live, three-way merge per file) whenever the request carries `--queue`/`--with`. Entries are therefore live digest -> composed digest, which is exactly what the worker's replica holds, so a stacked stage is no longer refused for its bases. The own stage still selects the default files; an empty composition stays local (`no-changes`).
Proof: 7 vectors (stacked write, new-then-edited, predecessor delete, predecessor already in live, disjoint merge, undo, closure of target only), independent Python composition (line-disjoint merges), TS test spies the offload overlay (entries and blob digests) through `landRemoteFleetV1`. Proof: bun test of stage-remote, composition and typecheck remote-only on a private overlay of the merged chain via proof-slot.sh: 13 pass, 0 fail, 962 expects (the Python oracles agree).
Fleet round trip: pending RC1a/b landing.
