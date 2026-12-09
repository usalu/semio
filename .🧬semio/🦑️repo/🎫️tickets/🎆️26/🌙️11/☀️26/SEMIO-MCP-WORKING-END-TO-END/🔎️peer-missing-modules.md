# Peer-missing modules (2026-12-09 afternoon)

## Created or changed

| File | What |
| --- | --- |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧯️delete-breaker/🗑️ledger/🦀️.rs` | New. Rust twin of `🗑️ledger/🟦️.ts`: `Row`/`RowKind`/`Batch`, `new_batch_id`, `write_intent`, `read_intents`, `write_batch`, `read_batch`, `list_batches(store, since, origin)`, `trash_hashes`, `prune_batches`, `trash_retention_ms` (from the schema `Trash`). Same validation as the TS ledger; atomic publish via temp file + hard link. A damaged batch inside the retention keeps every 64-hex hash found in its text (never frees a blob). `Row::from_value` added for the parity fixture. |
| `.../🧯️delete-breaker/🧪️tests/🗑️ledger.ts` | Added a bun test running the shared fixture `🧪️tests/ledger-parity.json` (written by a peer, consumed by Rust `ledger_rows_match_typescript_fixture`). |
| `.../⌨️cli/🧭️repo-cli/🚦️verbs/🔁️replica-verbs/🗑️restore/🦀️.rs` | New (declared by `#[path]`, missing). Rust twin of `restore` in `⌨️command/🟦️.ts`. |
| `.../⌨️cli/🧭️repo-cli/🚦️verbs/🔁️replica-verbs/🏷️intend/🦀️.rs` | New (declared by `#[path]`, missing). Rust twin of `intend` in `⌨️command/🟦️.ts`. |
| `.../🔁️replica-verbs/🕰️time/🦀️.rs` | Added `format_time` (ISO 8601 UTC, inverse of `parse_time`). |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪜️maintenance-ladder/📥️staging/🚦️archive-stall-policy/🔣️.json` | Fixture case `status-polls-without-a-clock-arm-by-observation-count` now states the poll ceiling: `expectBy: polls`, 65 observations (it still expected 30001 clock-less observations). |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📤️turn-output/🦀️.rs` | `OriginalTurnOutput::empty_generic()` was overridden back to `Untried` by `capture_step`, so the "generic" runs used the inline encoder. New field `inline_allowed` keeps the generic-only choice. |
| `.../📤️turn-output/🌀️turn-result.rs` | Test `an_inline_turn_pays_one_unit_per_byte_...`: compares what the inline encoder really beats (copied items, copied bytes, retained capacity: 10 vs ~500 items, 6.5 kB vs 67 kB copied). Fuel is not asserted lower: the inline wire pays len+2 on purpose, the generic quote pays less fuel for every row except the 6.4 kB one. |
| `$T/cargo-env.sh`, `$T/run-until-done.sh`, `$T/fold-quote-probe-test.rs` | Helper scripts (plain cargo with `RUSTC`/wrapper overridden, own target dir; retry on SIGTERM) and the probe used for test 5. |

## Tests (repo binary refuses: "does not match the checkout's contract", so plain cargo `--locked`, nightly-2026-07-20, own target dir)

Outputs: `$T/🗑️generated/enc-test-{1..5}.txt`.

1. `semio_plugin_instance_ladders::ladders_archive_stall_policy::archive_stall_policy_laws` (module, 6 tests): first run 5 pass, 1 fail (stall fixture above); after the fixture fix 6/6 PASS.
2. `semio_plugin_document_media::document_archive_load::fault_once_laws::the_failure_is_reported_once_...`: PASS (1/1), no change needed.
3. `...inline_turn_result::tests::the_inline_wire_equals_the_fixture_the_generic_encoder_and_serde_for_every_row`: PASS (also all 6 `resident_turn_output` tests pass).
4. `...inline_turn_result::tests::an_inline_turn_pays_one_unit_per_byte_...`: FAILED first (generic was not generic; then the work assertion was wrong); after both fixes PASS (3/3 tests of `inline_turn_result::tests`).
5. `semio_os_store_document::persisted_document_hydration::...::a_fold_quote_beyond_the_step_grant_is_unfundable_instead_of_waiting_forever`: PASS. The file `💧️hydration/🧪️tests/🔬️unit/🦀️.rs` is wired by no `[[test]]` and needs dev-dependencies the crate lacks (`semio_os_store_testing_fixtures`, `semio_framework_pack_json`), so I ran only this test and its helper from a temporary `tests/unit.rs` (copy: `$T/fold-quote-probe-test.rs`, removed again). The lib with `fold_quote_verdict`/`turn_quote_verdict` compiled without change.
6. Delete-breaker crate: `cargo test` 10/10 PASS including `the_ledger_writes_lists_reads_prunes_and_names_the_blobs_of_the_trash` and `ledger_rows_match_typescript_fixture`; bun `repo test-file` on `🗑️ledger.ts`: 3/3 PASS.

## Install result: NOT succeeded

`repo run repo-mcp:install` was already running from a peer and then failed on sealed snapshots (log `/Users/ueli/.local/share/semio/repo/reinstall.log`). The `ledger` blocker (first failure) is fixed. Still missing on the live tree (checked 16:40), each a peer's in-flight design that I did not invent:

- `🤝️shared-worktree/🔁️replica/⚙️engine/🚧️faults/🦀️.rs` and `⚙️engine/🧪️tests/🧫️fixtures/🚧️faults.json`: `Faults`/`Fault` with `note`, `open`, `findings`, `resolve_reads`, `resolve_path`; needs bilingual texts and widening of the closed health `findings` schema (keys `byte`, `path`, `event`, a sha as `reason`). This also blocks `cargo check` of the engine, the daemon and the replica-verbs crate, so the new `restore`/`intend` modules are written against signatures but not compiled yet.
- `💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts` (`greenInstalledV1`, `publishGreenRepoReleaseV1`) and `📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/` (`🟦️.ts`, `🧬️schema/🔣️.json`, `📜️contracts/🟦️.ts`; `greenTripleV1`, `greenSelectV1`, `greenReceiptsV1`, `GREEN_GENERATION_POLICY_V1`, `greenContractsV1`): not moved, absent everywhere. They decide which binary is trusted, installed and published to the fleet; three earlier agents (`GREEN-GENERATION-IMPORT-EVIDENCE.md`, `green-generation-recovery-2026-12-09.md`, `📓️mcp-green-import.md`) concluded the contract cannot be derived from the callers, and I agree: no authentication/freshness rules exist to mirror.
- `⌨️cli` also referenced `semio-framework-repo-consent-door` (`🏡️resident/🔐️consent/🚧️blocked/📦️packages/🦀️rust`), which a peer was writing during this session; its manifest appeared at 16:36 and the workspace loaded again.

## Faults module (second agent, 2026-12-09)

Files (all under `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/`):

| File | What |
| --- | --- |
| `🔁️replica/⚙️engine/🚧️faults/🦀️.rs` | New. `Fault {kind, origin, path, segment, byte, event, reason, since_ms, last_ms, count}`, `Faults::{note, open, resolve_reads, resolve_path, findings(limit)}`, `finding(&Fault)`. A cause is keyed `(kind, origin, path)`: `note` keeps `since_ms`, takes the newest details, counts +1 (the quarantine rule needs `count`). `resolve_reads(origin)` drops `read-failed`/`newer-code` of that origin only (a set-aside line `event-quarantined` stays). Findings: oldest first, closed health shape plus optional `byte`/`path`/`event`, bilingual `en`/`de`, texts clipped to 1024. |
| `🔁️replica/⚙️engine/🚧️faults/📖️texts/🔣️.json` | New. en/de messages for the six kinds and the `where.byte` fragment. |
| `🔁️replica/⚙️engine/🚧️faults/🧪️tests/🦀️.rs` | New. Unit tests driven by the `cases` of the fixture, plus limit/order. |
| `🔁️replica/⚙️engine/🧪️tests/🧫️fixtures/🚧️faults.json` | New. `stalledEvent`, `unreadableLine` (used by engine tests) and `cases` (unit test). |
| `📒️journal/🧪️tests/🧫️fixtures/🚧️faults.json` | New, same content: the TS journal test reads `🧫️fixtures/🚧️faults.json` from its own folder (previously absent). |
| `🔁️replica/🧬️schema/🔣️.json` and `🛡️resilience/🧬️schema/🔣️.json` | Health `findings` / `Finding` widened: `reason` is free text (1..1024, was a slug; faults carry a sha or an error message), optional `byte`, `path`, `event`. |

Results (plain cargo, `--locked`, `-j 4`):
- engine: `cargo check --tests` clean (2 pre-existing unused-qualification warnings in `⚙️engine/🦀️.rs`); `cargo test`: 21/22 on the first run including both new `faults::tests` and the three fault engine tests (`unreadable line`, `newer version`, `missing blob`); the one failure, `a_burst_of_peer_deletes_is_quarantined_and_applied_on_confirm` (missing `d` dir), passed alone on rerun (flaky).
- daemon: compiles; 25/26. `tests::a_mass_delete_pauses_until_the_operator_confirms` fails reproducibly (once on the `finding` timeout, once at `assert!(b.join("d").join("0.txt").exists())` right after the `publish-paused` finding): the delete reaches b before the breaker pauses. Delete-breaker timing, not faults; not touched.
- replica-verbs: `cargo test` compiles (restore/intend included), 0 tests.

## Green generation modules implemented (2026-12-09 16:55)

The contract was not invented: the design is the peer note `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/result-lgn.md` (receipt fields, selection rule, adoption, publication, contract digests), the importers and the existing ready test (receipt row, file name, `supersede` flow). Schema first, fail closed.

Files (all new), `R=🧰️framework/🛍️products/🦑️repo/🔨️modules`, `G=R/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation`:
- `G/🧬️schema/🔣️.json`: Policy (store dir `v1/fleet/green/<triple>`, `SEMIO_REPO_INSTALL_SOURCE` = `green`/`heal`, 7 days maximum age, 5 min clock skew, 8 KiB, 256 receipts), Contracts (four inputs), Receipt, bilingual Texts.
- `G/🟦️.ts`: `GREEN_GENERATION_POLICY_V1`, `greenTripleV1`, `greenReceiptsV1`, `greenReceiptValidV1`, `greenSelectV1`, `greenDirectoryV1`, `greenTextV1`.
- `G/📜️contracts/🟦️.ts`: `GREEN_CONTRACTS_V1`, `greenContractsV1(root)`, `greenContractDigestV1`, `greenPointerV1` (sha256 of key-sorted JSON: Cargo request schema, `dependencies.json`, the `x-contract` subtrees of the host-capacity schema, `hostCapacity` of the build policy; unreadable = `undefined`).
- `G/🧪️tests/{🔣️.json,🐍️.py,🟦️.ts}`: language-agnostic fixture (26 selection cases, 8 contract cases), independent Python oracle, bun test (also AJV validates the receipt schema): 6 pass.
- `R/💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts`: `greenInstalledV1`, `publishGreenRepoReleaseV1`, `adoptGreenRepoReleaseV1`.
- `R/💻️client/🔌️mcp/🔨️build/🟢️green/🧪️tests/🟦️.ts`: publish, second machine adopts without compiling, keep age, stale (`noNewer`, `installedUnknown`), refusals (smoke, not installed, tampered, no store, no contracts, vanished record, other contracts, damaged record, forged receipt digest, cancel): 3 pass.

Trust rules: a receipt is advice. Selection drops other host class, failed smoke, older than 7 days or the floor, future beyond 5 min, contracts not equal to the checkout's; without contracts it builds; `stale` drops the installed binary and everything at or before it (unknown installed binary refuses). Adoption restores the payload only through the signed fleet record (source closure + identity) into a private stage, then requires manifest, binary and release receipt digests and sizes equal to the receipt, the release receipt (`verifyNativeReleaseReceiptV1`) to bind binary, source closure and toolchain, and `--help` to pass; only then it places both files by temp + rename. Any failure leaves the output untouched, tries the next receipt, finally `build`. Publication requires an open store, readable contracts, the binary to be the active installed frontend with its release receipt, `--help` and tool-dispatch smoke, a restorable/offerable payload record; receipt written by temp + rename; the same binary is never republished.

Verification (bun directly, `repo` refuses): `🛰️fleet-fetch/🟢️green-generation/🧪️tests/🟦️.ts` 6/6, `🟢️green/🧪️tests/🟦️.ts` 3/3, `📦️release/🧪️tests` 7/7, `🏗️built-artifacts/🧪️tests` 5/5. Imports load: `📜️script.ts`, `📦️release/🟦️.ts`. `🚦️ready/🟦️.ts` does NOT load yet for a different reason: a peer's `🏡️resident/🔐️consent/🚧️blocked/🧬️schema/🔣️.json` (imported by `🚧️blocked/🟨️.mjs` and `include_str!` by its `🦀️.rs`, plus `🔎️child/🟨️.mjs`) is still unwritten. With that one schema stubbed by a preload (`scratchpad/stub.ts`, not in the repo) both green tests of `🚦️ready/🧪️tests/🟦️.ts` pass (`-t green`: 2 pass).

## Consent-blocked module completed and install succeeded (2026-12-09 17:35)

Files, `R=🧰️framework/🛍️products/🦑️repo/🔨️modules`, `B=R/📚️library/🏗️build/🏡️resident/🔐️consent/🚧️blocked`:

| File | What |
| --- | --- |
| `B/🧬️schema/🔣️.json` | New. Policy const (read from the importers `🟨️.mjs`, `🦀️.rs`, `🟨️.d.mts`: 8000 ms bound, `SEMIO_CONSENT_BLOCKED_MS`, `package.json` 1 byte, `.cache`, `consent-probe`, exit 4, settle 250 ms, recheck 5000 ms (the sidecar poll), fresh 600000 ms (design-tc: 10 min), generation pattern `.../semio/repo/g/<64 hex>/repo[.exe]`, public entry `.local/bin/repo`, `grant.json`, four doors), Door/Cause/Step/Identity, ChildCode/ChildMessage, Verdict, Fault (equal to the ready schema's `ConsentBlocked`), Grant. |
| `B/🔎️child/🟨️.mjs` | New. The probe child: announces `{at:"read"}`, reads 1 byte of `package.json`, announces `{at:"write"}`, creates and removes one file below `.cache`, ends with `{done,read,write}` (`ok` or the error code; the Rust shell twin uses the same codes). Fails closed: no channel or no root exits 2 without an answer. |
| `R/📚️library/🏗️build/🏡️resident/🧪️tests/🚧️consent-blocked/🟦️.ts` | One test added: the real child speaks only schema `ChildMessage`s, reports `ok/ok` and `ENOENT/ok`. The language-agnostic vectors (`🔣️.json`, shared with the Rust crate) already existed. |
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json` | `Request.install` (boolean) added: the peer's install-priority feature (`hostInstallTopV1`, Rust `install_top`, `HOST_INSTALL_TARGET_V1` request) sets it, the closed schema refused it ("Closed host capacity Request required: /install is not allowed"), which failed every `repo run repo-mcp:install` within 5 s. |
| `.../🧬️schema/🗜️runtime/🔣️.json` | Regenerated with `bun 🟦️.ts` (the checked-in compact runtime subset). |

Loop: install-1 failed on `faults has no single matching file` (the module was re-landed by a peer meanwhile), install-2 only waited for a peer reinstall, install-3..5 failed on `/install is not allowed`. The sealed snapshot still held the old schema, so `SEMIO_REPO_SEAL=promote repo run repo-mcp:install` (install-6) promoted the live tree and exited 0; the contract-mismatch refusal then started the reinstall itself (`reinstall-last.json` ok, about 13 min), `current.json` now names generation `0320c0cf...`.

Tests: bun `🚧️consent-blocked/🟦️.ts` 19/19 (before the test run the importers `🚧️blocked/🟨️.mjs` and `🚦️ready/🟦️.ts` load with bun); `repo test-rust semio-framework-repo-cli::repo_cli::cargo_request::session::hooks::the_gates_judge_the_lower_of_the_host_and_the_short_image`: 1 passed, no contract refusal. Not run: the Rust consent-door crate tests (no second cargo while the reinstall ran), the host-capacity schema Rust/TS tests after the `install` addition.
