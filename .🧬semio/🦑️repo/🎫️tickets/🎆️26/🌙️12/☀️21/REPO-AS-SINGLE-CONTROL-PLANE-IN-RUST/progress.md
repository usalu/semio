# Progress (2026-12-21)

Baseline: [baseline-findings.md](baseline-findings.md).

## Fixed in the live tree

| defect | effect | fix | verification |
| --- | --- | --- | --- |
| `warden/📖️process/🟦️.ts` imported `hostWardenStateFreshV1`, never exported by `warden/🟦️.ts` | every TS-backed verb ("The live build tool cannot load"), fell back to a stored generation | added `hostWardenStateFreshV1` to `warden/🟦️.ts`; the three inline freshness checks use it | `repo typecheck` green; module loads under bun |
| `🔖️identity/🐧️linux/🟦️.ts` reads `LinuxObservation`, absent from its schema | implementation promotion refused (exit 75) for `repo test-file` and others | added `LinuxObservation` to `🔖️identity/🧬️schema/🔣️.json` (values aligned with the watchdog Linux protocol) | promotion no longer reports a half-written module |
| `🚀️bootstrap/📦️parsers/📥️payload.ts` reads `InstalledParserPayload`, absent from its schema | same | added `InstalledParserPayload` (chunk 65536 = test allocation bound; files/bytes = the schema's own payload bounds) | same |
| graph read blamed `rust` and doctor said "nothing to read" | every graph query fails without a cause | [graph-rust-image-refusal.md](graph-rust-image-refusal.md): refusal names the read's own partition first; doctor rule `graph.image-missing` | Rust tests written, compile queued |
| serving MCP gateways charged max(512, 1.5×observed) MB | ~1.5 GB phantom charge starving Cargo on 16 GiB hosts | [interactive-service-reservation.md](interactive-service-reservation.md): `memory.serving` keep 128 MB, 125 % | fixtures updated, test queued |
| `fleet status` text tails read sequentially after readers | 3.5 to 5.5 s | [status-latency-profile.md](status-latency-profile.md): tails overlap readers within the 0.4 s budget, host records read concurrently | compile queued |

Blocker filed: `g1-m03-302` (refuse half-written modules at land/replica publish time).

| `repo cache gc` refused by the over-capacity partition it collects, then provisioned tools | the collector cannot free space when space is short | [cache-gc-self-block.md](cache-gc-self-block.md): Bazel and Semio collectors open removal-only; tools absent before the collection are reported, never provisioned | tests written, queued (promotion blocked) |

| `leases status` / `scheduler status` declined natively whenever tree schemas drifted from the sealed binary | bun fallback, 1 to 18 s | [native-authority-data-contract.md](native-authority-data-contract.md): the binary is authority for its schemas; records of an incompatible writer are reported (leases: `INCOMPATIBLE` line; scheduler status: exit 1 naming version or event kind), never interpreted | tests written, compile queued |

## Verification state

All Rust and TS changes above wait for the host capacity gate (compiles queued 30 to 60 min on this 16 GiB host) and for a promotion of the live tree, which itself needs a publication reservation the starved gate does not grant. To run once admitted:

- `repo test-rust semio_framework_process_lease_status::tests::records_of_an_incompatible_writer_are_reported_never_interpreted`
- `repo test-rust` for the scheduler store test, the custody `blamed_image` test, the doctor probe and provision tests ([graph-rust-image-refusal.md](graph-rust-image-refusal.md))
- `repo test-file` for the ladder fixtures, `🧹️cache-gc/🧪️tests/🔓️self-block.test.ts`, the warden backpressure test and the parser payload test
- On this macOS host the graph partition is born by `repo tools setup all` (downloads every missing pinned tool; not run here).

### Results so far

- Passed: lease status, 3 of 3, including `records_of_an_incompatible_writer_are_reported_never_interpreted` and `every_holder_state_is_identical_to_the_typescript_twin`.
- Passed: ladder fixtures `repo test-file` (serving charge 128 MB / 12500 bp).
- Not judged: the first compile retries ended with wrapper exit 75 (`NOT RUN (capacity)`, `semio_framework_dsl_lexical` refused for memory) and `cannot update the lock file … --locked`, because other workers were changing `Cargo.toml` while `Cargo.lock` was still being settled. Neither one is a compile error.

### Halted 2026-12-22 (restart requested)

- `SwapBaseline` is now applied at every caller: `🚪️selection/🦀️.rs`, `🎫️gate/📖️status/🦀️.rs` (someone had put back `&prior` at 00:21; it is now `SwapBaseline::from_record(&prior)`), and the crate's own tests `🧪️tests/📡️sampling/🦀️.rs`. The last real compile error (E0308 in those tests) is fixed; recompile not yet confirmed.
- Resume with: `repo cargo --store=shared --configuration=prototype -- check --tests -p semio-framework-capacity-sampling -p semio-framework-capacity-run-admission -p semio-framework-repo-fleet-status-reader-context -p semio-framework-repo-cache-custody -p semio-framework-repo-doctor`, then `test` for those crates and `semio-framework-repo-scheduler-tests`, then the pending `repo test-file` runs listed above.
- Blockers filed: `g1-m03-302` (half-written modules), `g1-m03-319` (Cargo.lock `--locked` failure under concurrent dependency edits).

## Next migrations (same source-file authority pattern)

Scheduler writers (`test-rust` merged, script runtime), `schedule` identity, remote-execution loopback status and cancellation, `cas status`, retained tests, `tools exec` capture, the warden compare in capacity admission.

## Half-written modules (fourth case)

`🎫️gate/📖️status/🦀️.rs` (04:37) calls `sampling::SwapBaseline::from_record`, which never existed; the whole Rust closure of fleet status, scheduler and capacity did not compile. Added `SwapBaseline` (the typed twin of the TS warden `previous={atMs,swappedOutMegabytes}`) to `📡️sampling/🦀️.rs`; `sample` takes it, `🚪️selection/🦀️.rs` passes `SwapBaseline::default()` or `from_record(previous)`.

Hypothesis, not proven: 266 files under `🧰️framework` were rewritten between 14:28:50 and 14:29:05; `📡️sampling/🦀️.rs`, `🔖️identity/🧬️schema/🔣️.json` and `📦️parsers/🧬️schema/🔣️.json` are among them and equal their committed text, while newer callers (04:19 to 04:37, untracked or modified) remained. A bulk restore of committed content would explain all four cases. See blocker `g1-m03-302`.

## Structural findings

- The native control plane is undermined by source-file authority checks: in a shared tree that is edited continuously, the sealed binary almost always declines and bun runs instead (1 to 4 s per status verb).
- `repo setup native` refuses on macOS (`unsupported platform macos`), so the graph partition of this host has no birth path.
- `limits --all` is a TypeScript scan (60 to 85 s); its exit 1 is legitimate ([limits-all-diagnosis.md](limits-all-diagnosis.md)).
- `dev --help` blocks about 1 s with 0.2 s CPU (waits, does not compute) and prints help on stderr with the TS usage line.
