# g1-m03: the 153 tool files of groups c1 and c2, judged

31 December 2026. First written 13:34 CET, finished about 13:50 CET; the private-key stage, the reach results and the landing steps added until 14:01 CET; private-key split and its capture half changed until 14:04 CET. Nothing on live was changed, nothing was run, type-checked or compiled, no machine was asked. The only writes are seven new stages below `~/.local/share/semio` (and the renaming of the unsplit private-key folder), this page and one section of `native-release-list.md`.

## Result first

Files per verdict: WANTED 41, PARTLY 82, OVERTAKEN 11, UNSURE 19 (153).

- Seven stages are built, each small and text only. Five are clean for `stage-reach.py`; `foreign-mounts` and the publication half of private-key are STOP. **None was tested or compiled.** Sums below.
- 143 of the 153 files already lie in `m03-bring-framework-stage` (132) or `m03-stuck-files-CHECK-stage` (measured about 06:30). Neither has landed (13:35: only `committed-repair.test.ts` is on live, with other bytes). The bring stage carries no change to live files, and its `waits.json` holds 20 files back.
- Why the work looks unused: the files that call these modules are texts g1-m03 set aside on 27 December (`m03-lost.sqlite`). For the staged topics each needed live file was joined without a conflict against the committed version closest to the author's text, or got only the topic's own lines by hand.
- Most of the rest is wanted in part, but each needs a join into a larger live file that has moved, or a decision.

`F/` below means `🧰️framework/🔨️modules/`, `L/` means `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`.

## The seven stages

| Stage | Files | Sum |
|---|---:|---|
| `m03-tool-private-key-capture-stage` | 6 | `6720530580e05263dff18b8e63f03275359d73670bee6d4139e3c22c8ef74aed` |
| `m03-tool-private-key-publication-NATIVE-HOLD-stage` (after the capture) | 9 | `dcec3091036b4bac53eb727a1d38c37a5bce33f2c2462423d64815bc97ce4042` |
| `m03-tool-presence-stage` | 14 | `1c00c3c17ae2e8a1fc23a01452909e5247dfc5553e1cdfcc2840945312bc770d` |
| `m03-tool-created-defects-stage` | 3 | `399c20e96ae0853e1e8a79a493c310fca50101f734d719feda9c3a915dd080af` |
| `m03-tool-quantity-stage` | 8 | `54f41853a55bf903c480d2da676e7c92a7ddd6246d953bf6e14c5e7bb088b815` |
| `m03-tool-cache-model-stage` | 5 | `426314438f887819a37e3d29aa9beaefb43a03b543adabaf4435fc975206ce82` |
| `m03-tool-foreign-mounts-stage` | 17 | `027f19c4f0c6cce11414d40f63475d0a0e4e5dbc0dcb26444527e30b9464b274` |

Measured at 13:48, for private-key at 14:03: every base equals live, every relative import resolves on live or in the stage, longest path 178 characters. Suggested order by value: the capture half of private-key, then foreign-mounts and presence (both stop a removal or forced detach on unknown facts), then the other three.

**Overlaps a landing person must know.**
- `m03-bring-framework-stage` holds the same new files with base `null`. Whichever lands second must drop them.
- `foreign-mounts` and the pending `mesh-42-stage` both change `🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🛡️detach/🟨️.mjs`. mesh-42 changes one line, the import of `execFile,spawnSync` (from `../⚔️commands/🟨️.mjs`). If it lands first, that line must be carried into this stage.
- `foreign-mounts` and the pending `clean-up-only-from-a-real-checkout-stage` both change `L/🏗️build/🧹️cache-gc/🧟️orphan-images/🟦️.ts` (two different places; join).
- `presence` brings `unreadable-proof.*` and `remainder.*`, which `m03-bring-repo-library-stage` also holds.
- `private-key-publication` changes `📮️publish/🦀️.rs` and the replica engine tests, which the pending `next-binary-*` stages also change, and `🔁️replica/🟦️.ts`, which `replica-loads-again-stage` also changes. Join them; the next native release is the natural carrier.
- `private-key-capture` holds the same five module files as `m03-bring-framework-stage` (four of them changed here).
- `m03-tool-private-key-stage-SUPERSEDED-do-not-land` is the unsplit first build. It still has the file mode rule.

### presence: a proof that cannot be read is unknown, never a reason to remove
New module `👁️presence` with its test; `existsSync` replaced by it in compiler custody, birth, setup and dependency publication; `unknown` verdict and its English and German line in the host commitment refusal; two tests of 21 December from `m03-21-december-rescue`. Left out of the author's texts: the asynchronous custody record under a lease, and the reworded holder line.
Run: `F/🏃️process/📦️artifacts/🏗️native-build/💾️storage/👁️presence/🧪️tests/🟦️.test.ts`; below `L/⚡️caching/💾️storage/🔒️enforcement/`: `🏗️compiler/🍎️substrate/🌱️birth/🧪️tests/{unreadable-proof,dead-birth,leftover-adoption}.test.ts` and `🟦️.test.ts`, `📦️budget/📥️opening/📤️publication/⚙️setup/🧪️tests/{remainder.test.ts,🟦️.ts}`; the tests of `F/…/💾️storage/🍎️host/🧮️commitment/🧪️tests/`. Type check: the five changed `.ts` files and their importers.

### created-defects: a refused exclusive creation names what differs
`artifactRelativeCreatedDefectsV1` and its use on the POSIX path. Left out: `withArtifactRelativeFreshRosterV1` (a speed change whose only caller is not on live).
Run: `F/📁️filesystem/🧾️observation/📁️descriptor/🧪️tests/🧪️created-defects/🟦️.test.ts` and `…/📁️descriptor/🧪️tests/🟦️.ts`. Type check `📁️descriptor/🟦️.ts` (inferred risk: the type of `named` passed to the new function).

### quantity: word forms and readable durations
`numberedV1`, `durationV1`, `spanV1`, `decimalV1` with the Rust twin, mounted in `F/⚙️runtime/🗣️language/🦀️.rs`; first caller the land gate suspension line (`F/🏃️process/🏗️build/🌡️host-capacity/🛂️classes`), which live still writes as "grant(s)" and "Zusage(n)". The Rust functions have no Rust caller yet. Other callers (ETA line, lease standing, doctor, many Rust renderers) are set-aside texts and not in this stage.
Run: `…/🗣️language/🔢️quantity/🧪️tests/🟦️.ts`, `…/🛂️classes/🧪️tests/🟦️.ts`; crate `semio-framework-runtime-language`.

### cache-model: a retirement that already removed its producer is completed
`artifactCacheRetirementCompletedV1`, its schema row, and its use in the volume. Left out: the move of the descriptor listing to the holder census (it needs `📂️descriptors/🟦️.ts` too).
Run: `F/🏃️process/📦️artifacts/💾️cache/📋️model/🧪️tests/🟦️.test.ts`, `F/…/💾️cache/🧪️tests/🟦️.ts`. Type check the model and the volume.

### foreign-mounts: a disk image whose holders cannot be read is never forced
Read on live: `💿️image-detach/🟦️.ts` counts `lsof` exit 1 as "no holder" whatever it wrote to stderr, and its fixture `🧪️tests/🕳️foreign-mounts/🔣️.json` has no test. The stage moves detach (TypeScript, Rust, the three generated `.mjs`, schema, tests) to the shared holder census and adds that test. `orphan-images` is adjusted by hand for the now optional row list. The sandbox guard (`🏖️sandbox/🖼️images`) now passes on what `lsof` wrote to stderr (by hand), and its test is the author's. A mount that cannot be resolved now counts as unknown, so any test with an invented mount path and a forced detach turns red; the guard test is updated, other callers were only searched by text. `Cargo.lock` is **not** in the stage: cargo must add `semio-framework-holder-census` to `semio-framework-image-detach`.
Run: `F/🏃️process/💿️image-detach/🧪️tests/{🟦️.ts,🕳️foreign-mounts/🟦️.ts,🛡️law/🟦️.ts}` (the law compares the `.mjs` with a fresh build), the mesh sidecar tests `🕸️mesh/🧪️tests/🟦️.ts`, the orphan-images tests, `F/🏃️process/🧪️testing/🏖️sandbox/🧪️tests/🛟️guarded-detach/🟦️.ts`, `F/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/{👟️kick,🔁️detach}/🧪️tests/🟦️.ts`. Crates: `semio-framework-image-detach`, `semio-framework-native-image-shard-growth`, `semio-framework-repo-cargo-image-shards`, `semio-framework-repo-cargo-unit-hashes-kick`.

## How to read the table

**Measured:** which files and names are on live, test titles (none of the titles in these files exists on live), import resolution, the joins. **Read:** the module texts and the day pages named. **Inferred:** "the behaviour is missing" where it rests only on a name or title not being on live; live may solve it under other names.

"Test only" means: every name the test imports exists on live, so the file may work as it stands. Not run.

## Per topic (newest first)

| Topic | Files | c1/c2 | Newest | Verdict | Evidence |
|---|---:|---|---|---|---|
| cleanup-repair-test | 1 | c2 | 30.12 06:18 | OVERTAKEN | live has `committed-repair.test.ts` at this path with other bytes; `m03-cleanup-errors-stage` also carries one |
| created-defects | 2 | c1 | 24.12 03:30 | WANTED | **staged**. `artifactRelativeCreatedDefectsV1` not on live |
| extracted-scope | 3 | c1 | 23.12 19:17 | OVERTAKEN | `F/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts` `loadProductFunctionsV1` binds the imports of the product module; the one caller of the older helper is a set-aside test |
| learned-record | 3 | c1 | 23.12 19:09 | WANTED | nothing on live keeps learned estimates (`learnedHostRecordV1`, `estimates-learned` absent; also `unpublished-work-2026-12-23.md`). Needs `📐️estimates/🟦️.ts` and `🦀️.rs` joined |
| presence | 4 | c1 | 23.12 18:57 | WANTED | **staged** |
| quantity | 4 | c1 | 23.12 17:23 | WANTED | **staged**. `set-aside-repo.md` also waits for it (fleet summary; live test `🖥️hosts/🧪️tests/📇️summary.test.ts` imports three names live lacks) |
| registry-labels | 1 | c2 | 23.12 17:23 | PARTLY | live `🧰️tools/📖️registry` has the pin states and sources; the English and German words for them and their test are missing |
| toolchain-diagnosis | 2 | c1 | 23.12 17:01 | WANTED | `pythonEnvironmentDiagnosisV1` not on live; live files still equal the author's start, so it joins cleanly. Held for question 1 |
| cache-model | 2 | c1 | 23.12 15:44 | WANTED | **staged** |
| foreign-mounts | 2 | c2 | 23.12 15:06 | WANTED | **staged**. Live has the fixture, not the behaviour |
| test-program | 2 | c1 | 23.12 14:20 | PARTLY | no Rust test of "is this a Cargo test program" on live; its users (`identity`, `kill-record`, gate status) are set-aside texts |
| short-base | 6 | c1/c2 | 23.12 11:56 | PARTLY | live has `🏠️short-base/🟦️.ts` (short parent per checkout); the claimed drive-root route (`claimShortRootV1`, `.mjs`, Rust) and its cases are missing |
| warden-runtime | 2 | c1 | 23.12 11:30 | UNSURE | live has `🛡️warden/⌨️main/🟦️.ts` only; imports `readWardenLockV1`, not on live. Question 3 |
| warden-launcher | 3 | c1 | 23.12 11:30 | UNSURE | `ensureWardenOrSayV1` not on live. Question 3 |
| open-patience | 2 | c1/c2 | 23.12 10:12 | PARTLY | test only: live `🔒️leases/🟦️.ts` has `admissionPatienceMs`; this test and fixture are missing |
| build-root | 9 | c1 | 23.12 07:40 | UNSURE | no fixed build root on live. Question 2 |
| computed-imports | 2 | c1 | 23.12 07:11 | UNSURE | data for a module that is not on live. Question 5 |
| lent-waiter | 2 | c1 | 23.12 05:35 | PARTLY | test only: the gate exports all it imports; the case "a growth admitted to a lent holder is booked and readable at once" is missing |
| bun-home | 7 | c1 | 23.12 05:11 | WANTED | no scratch home for bun tests on live (no `HOME` handling in `🧹️scratch`; `bunfig.toml` preloads no home module). `integration-order.md` line 89 says it ran on g1-m03 |
| file-claims-deferred | 1 | c1 | 23.12 05:02 | WANTED | no deferred claims on live (claims made while the store does not answer); needs `🏷️file-claims/🦀️.rs` and `🟦️.ts` joined |
| checkout-snapshot-tests | 8 | c2 | 23.12 04:02 | PARTLY | live has no "damaged generation" reuse text or cases; `stage-owner` needs `checkoutStageOwnerLivenessV1`, not on live; `short-names` is test only |
| bun-scratch | 3 | c1 | 22.12 19:56 | PARTLY | live has `🟨️bun/🧹️scratch`; `testLeftoversV1`, `testLiveStoreVariablesV1`, `testRepositoryEnvironmentV1` are missing |
| generation-stamps | 10 | c1 | 22.12 18:27 | PARTLY | live checks a snapshot in TypeScript; the native stamp verification worker and its crate are missing |
| ask-first | 4 | c1 | 22.12 14:59 | PARTLY | TypeScript is on live (`terminateOwnedProcessTreeGracefullyV1`); the Rust twin is missing, its caller is a set-aside `🪓️termination/🦀️.rs` |
| job-limit | 8 | c1 | 22.12 14:41 | PARTLY | TypeScript is on live (`L/🏗️build/🧱️job-limits`); the Rust twin crate (cgroup, Windows job, macOS watchdog) is missing; needs workspace members |
| snapshot-texts | 1 | c1 | 22.12 13:35 | PARTLY | the words for verifying and damaged snapshots; live has neither. Goes with checkout-snapshot-tests |
| admission-fixtures | 12 | c2 | 22.12 13:33 | PARTLY | cases of runners g1-m03 changed (growth tolerance, stall rescue, held admission, deadlines): the titles are not in live's runners and the fixtures are not used there |
| private-key | 5 | c1 | 22.12 13:00 | WANTED | **staged** in two halves. Live refuses no key in a checkout capture or a replica publication |
| cold-pricing-oracle | 1 | c2 | 22.12 12:51 | UNSURE | live prices unmeasured work another way. Question 4 |
| suite-birth | 3 | c1 | 22.12 12:29 | WANTED | no helper that declares a test birth from its suite row; a small new module with test only, used by set-aside storage and admission tests |
| start-cap-test | 1 | c2 | 22.12 12:23 | PARTLY | the case "a request above what the host could ever give out is capped before the first wait" is missing in `🧶️reshape/🧪️tests/🟦️.ts` |
| host-name | 3 | c1 | 22.12 12:16 | PARTLY | Rust `host_name` is not in `F/🏃️process/🔖️identity` on live |
| reinstall-optout | 5 | c1 | 22.12 11:44 | WANTED | `testReinstallRefusalV1` and its opt-out are not on live; needs `bunfig.toml`, vitest and cargo test runners joined |
| own-process | 1 | c1 | 22.12 11:18 | WANTED | no `ownTestProcessV1` on live; a test helper whose two users are set-aside tests |
| zombie-and-signal | 3 | c2 | 22.12 09:47 | PARTLY | the cases "signal a recorded process only while provably the same" and "a writer's pid reused" are not on live; the zombie Rust test is not mounted |
| dynamic-import-fixture | 1 | c2 | 22.12 08:59 | PARTLY | the case "a dynamic import resolves against the product module" is missing in live's extracted-function test |
| boot-anchor | 5 | c1 | 22.12 07:02 | OVERTAKEN | `F/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/⚓️anchor/🦀️.rs` and `hostBootAnchorV1` solve a stepped clock; the record says live's design stays |
| boot-identity-test | 2 | c2 | 22.12 06:54 | OVERTAKEN | the same: `⚓️anchor` replaces the proven boot identity |
| capacity-gate-tests | 3 | c2 | 22.12 06:54 | PARTLY | test only (`native-record-extents`, handover identity): names resolve, titles not on live |
| pid-reuse-fixture | 1 | c2 | 22.12 06:54 | UNSURE | Question 7 |
| warden-ledger | 2 | c1 | 21.12 04:44 | PARTLY | test only: names resolve, titles not on live |
| warden-tests | 7 | c2 | 21.12 03:40 | PARTLY | `successor-diagnostics` and `alarm-tail` are test only; `observed-ancestors` needs `wardenExcludedAncestorsV1`, not on live (set-aside `🔁️loop`) |
| capacity-override | 3 | c1 | 21.12 00:52 | PARTLY | test only in TypeScript (two forced overrides on one host); the Rust file is mounted nowhere |
| pty-fixture | 1 | c1 | 20.12 23:04 | UNSURE | named by no file found. Question 6 |

## private-key: a checkout capture and a replica publication refuse a private key

### The gap on live (read, 13:50 to 13:57)

| Question | Answer |
|---|---|
| What captures untracked files | `captureCheckoutSnapshotV1` (`F/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts`). It lists the folders on disk, not git: every file under the closure roots is copied, untracked and ignored ones included; only `.git`, `target`, `🗑️generated`, `.DS_Store` and some root entries are left out, `node_modules` stays a link. Nothing looks at content. |
| Where a capture goes | `<short base>/c/<id>` on the same machine, read-only, then built, run and packaged from there. **Found no call that uploads a capture by itself.** |
| Ways from a checkout off the machine | (a) Replica publication: every shared file, untracked included, goes to the hub store and into every other worktree. No key check. (b) `cargo carried --source=<folder>`: all files of the folder go to the content store and a worker, no key check (`🧳️carried-source/📤️send`). (c) The mesh read verb (`🧷️sidecars/🕸️mesh/🧺️lost/🟨️.mjs` `lostReadV1`): another machine can read a named worktree file, no key check. |
| Are the courier's or the upload's refusals in that way | No. The courier's applies to courier sets. The `PRIVATE KEY` pattern under `🚀️offload` belongs to the fleet operation `files read` only. The capture imports neither, and no replica file names a key. |

### Capture half (`m03-tool-private-key-capture-stage`, clean)

- An untracked file whose first line opens a private key stops the capture, **whatever its file mode** (the author's rule judged only owner-only files; changed here: decision, schema, shared cases, Python second implementation, test). The message names path and mode, never content, and says the way out in English and German.
- **No second read.** The capture hashes its copy of each file once; the first bytes are taken from that pass (`hashFileV1` hands them on). The added cost is one header match per file; git is asked only about a file that opens like a key. No file under `✏️s`, `🧰️framework`, `🌎️hub`, `🎓️teaching`, `.cargo` begins with such a header today.
- The key is therefore in the staging folder for the moment between copy and refusal (same machine, same mode); the capture removes that folder on every failure. A failed removal is swallowed there, as for every failure.
- Tests: public key, public PEM, certificate, plain file and two documents quoting a header line are accepted (some mode 0600, some 0644); a tracked key is accepted; untracked keys of mode 0600 and 0644, small and above the in-memory hashing size, are refused and left in no generation. Made-up markers only.
- Landing steps: 1. `🔑️private-key/{🟦️.ts,🧬️schema/🔣️.json}`. 2. the capture `🟦️.ts` and the tests.

Test files for the light line:
- `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔑️private-key/🧪️tests/🟦️.ts` (new, in the stage)
- `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧪️tests/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧪️tests/exact-capture.test.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧪️tests/churn-tolerant.test.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧪️tests/copy-cancellation.test.ts`

### Publication half (`m03-tool-private-key-publication-NATIVE-HOLD-stage`, STOP)

- The blob store refuses (Rust and TypeScript) before and after copying; both daemons keep the file on the machine, record it under `private-key` and publish the rest of the round; no deletion is sent for it. Live's Rust publishes blobs at one later place (`commit_published` of `📮️publish/🦀️.rs`), so the refusal is joined there.
- Added by hand: the Rust daemon says the refusal once per path on stderr in both languages.
- Run: below `🤝️shared-worktree/`: `🔁️replica/🧪️tests/{🔑️private-key.ts,🟦️.ts}`, `📒️journal/🧪️tests/🟦️.ts`; crates `semio-framework-replica-journal` and the engine-refresh, reassert and engine crates of `🔁️replica`. Type check `📒️journal/🟦️.ts`, `🔁️replica/🟦️.ts`.

### Captures made before the landing are reused unchecked

Not ended here: it is more than one line. Three reuses return a kept generation without reading its files: by step record (`recordedStepV1`), by comparing the live listing (`reuseCheckoutV1`), and by digest (`withVerifiedCheckoutSnapshotV1` and the other retained readers). The receipt version is written and checked in several places: in `🟦️.ts` the type, the writer and `readWarmReceipt` (literal `1`), in `🧬️schema/🔣️.json` both `Receipt.version` and `Protocol.version` (the Rust reader `🪪️retained` compares with the latter), plus test fixtures that write receipts. Raising it would make every kept generation on every machine be captured, copied and hashed anew at its next use, and readers by digest would refuse with "exact checkout generation required" until then. What the writer does when a folder of the same digest exists with the old receipt was not traced. A raise also deletes nothing: an old generation that holds a key stays on disk until it is pruned.

### A clash copy that is a key (native half, described only)

The blob store is also how a losing version is recorded, so after the landing it refuses there too (`📣️conflicts/🦀️.rs` `store_losing` calls `store_blob`; `📣️conflicts/🟦️.ts` `storeLosing` calls `storeBlobV1`). Nothing leaves the machine. Read, not run:

1. **Receiving (Rust):** another machine puts path P, and the local P is an unpublished key. In `🛬️engine-follow/🦀️.rs` `put`, fate `lost-apply` first copies the local file below `.cache/f/lost` (`keep_lost`), then `record_replaced` fails in `store_blob`. `?` returns the error; `🔄️engine-refresh/🛬️follow/🦀️.rs` turns it into the fault `apply-failed` and marks P stuck. The other paths go on, the local key stays in place, P no longer follows the fleet.
2. **Publishing (Rust):** `keep_then_replace` (stale or clashing local edit) keeps the copy below `.cache/f/lost`, `record_conflict` fails, the answer is `KeptFailed` and `ledger_refused` notes a finding with the refusal's sentence. The file is not replaced and the round tries again each time. The other calls of `record_conflict` in the publish pass put P on `report.retry` the same way.
3. The sentence names the file the blob store was given (the copy below `.cache/f/lost`, or a temporary `conflicts.*.lost`), not always P.
4. **TypeScript:** `storeLosing` lets `PrivateKeyRefusedV1` out of `recordConflictV1`; its callers were not traced.

The way out for the person is the same in each case: move the key out of the checkout. A cure would record such a loser without its bytes; nothing of that is built.

## Reach and landing steps

`stage-reach.py` run at 13:58 to 13:59, for the two private-key halves at 14:03. "Sync digest" files never stopped a stage there. Reach is measured by the script; what restarts is inferred from its classes. No stage moves the graph version.

| Stage | Reach | Sync digest | Restarts and waits |
|---|---|---:|---|
| foreign-mounts | **STOP** native 2 (`image-detach` schema and test cases), worktree 2 (the two detach `.mjs`) | 6 | Waits for the next native release. The mesh sidecar takes the new detach at its next start. |
| private-key publication | **STOP** rust 6, worktree 6 | 2 | The Rust replica and journal need a native build and a daemon restart; the TypeScript daemon restarts on its code. Waits for the next native release. |
| private-key capture | clean | 1 | nothing |
| presence | clean | 5 | nothing |
| created-defects | clean | 1 | nothing |
| quantity | clean | 0 | nothing (the Rust module is compiled with the next build of the language crate) |
| cache-model | clean | 3 | nothing |

Land in this order; where steps are numbered, land them apart, because slow machines get files in any order. Tests go with the last step.

- **private-key capture:** 1. `🔑️private-key/{🟦️.ts,🧬️schema/🔣️.json}`. 2. the capture `🟦️.ts`.
- **private-key publication** (after the capture, with the native release): 1. `📒️journal/{🟦️.ts,🦀️.rs,🛢️blob/🦀️.rs}`, `🔄️engine-refresh/{📮️publish,🏛️reassert}/🦀️.rs`. 2. `🔁️replica/🟦️.ts`.
- **presence:** 1. `👁️presence/{🟦️.ts,🧬️schema}`. 2. commitment `🚧️refusal.ts` and its schema, birth `🛠️setup.ts`, `🏷️custody.ts`, publication `⚙️setup/🟦️.ts`. 3. `♻️retire/💀️birth.ts`.
- **created-defects:** one step.
- **quantity:** 1. `🔢️quantity/{🟦️.ts,🦀️.rs}`. 2. language `🦀️.rs`, `🛂️classes/{🟦️.ts,🧬️schema}`.
- **cache-model:** 1. cache `🧬️schema/🔣️.json`. 2. `💾️volume/🟦️.ts`, `📋️model/🟦️.ts`.
- **foreign-mounts:** one step, with the native release; then the `Cargo.lock` line.

## Questions to the authors (g1-m03 work of 21 to 23 December)

1. toolchain-diagnosis: the diagnosis comes with shorter Python environment folders (`python/environments` becomes `py`, `python/oracle-environments` becomes `po`). Is that still wanted, knowing every machine would set up its environments again? The diagnosis and its test are written for the new places.
2. build-root: is a fixed build root for captures still wanted? It broke an install on 23 December (`integration-order.md`, 07:38), and live keeps one ledger per checkout in `📸️checkout-snapshot/🪪️retained`.
3. warden-runtime and warden-launcher: is the split of `🛡️warden/⌨️main` into runtime and launcher still wanted now that live ensures the warden with its own lock (`🛡️warden/🧪️tests/🔐️ensure-lock`)?
4. cold-pricing-oracle: unmeasured Cargo work is priced by unit kind on live and by package closure in your text. Which one stays?
5. computed-imports: are the two declarations still wanted? They feed `🕸️graph/🎲️computed-imports`, which is in your texts only and not on this list.
6. pty-fixture: which test reads `⌨️tui/🚇️pty/🧪️tests/launch-channel-read.json`? None was found.
7. pid-reuse-fixture: live's `♻️pid-reuse` test reads `../🧫️fixtures`. Is your own `🔣️.json` still needed?

## What was not done

- No test, type check, compile or `repo` command; no ticket opened or closed; no blocker reported.
- No message to any machine or person; nothing on g1-m03 touched.
- No further stage. Next in line by date and clarity: learned-record, registry-labels, test-program, short-base.
- The Staffage groups c3 and c4 and the ticket files c5 belong to others.
- UNSURE rows were not read through to the last line.

## The files

### cleanup-repair-test (OVERTAKEN)

- `F/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🧪️tests/committed-repair.test.ts`

### created-defects (WANTED)

- `F/📁️filesystem/🧾️observation/📁️descriptor/🧪️tests/🧪️created-defects/🔣️.json`
- `F/📁️filesystem/🧾️observation/📁️descriptor/🧪️tests/🧪️created-defects/🟦️.test.ts`

### extracted-scope (OVERTAKEN)

- `F/🏃️process/🧪️testing/🧩️extracted-scope/🟦️.ts`
- `F/🏃️process/🧪️testing/🧩️extracted-scope/🧪️tests/🟦️.ts`
- `F/🏃️process/🧪️testing/🧩️extracted-scope/🧪️tests/🧫️fixtures/🟦️.ts`

### learned-record (WANTED)

- `F/🏃️process/🏗️build/🌡️host-capacity/📐️estimates/🧪️tests/🎓️learned-record/🔣️.json`
- `F/🏃️process/🏗️build/🌡️host-capacity/📐️estimates/🧪️tests/🎓️learned-record/🟦️.ts`
- `F/🏃️process/🏗️build/🌡️host-capacity/📐️estimates/🧪️tests/🎓️learned-record/🦀️.rs`

### presence (WANTED)

- `F/🏃️process/📦️artifacts/🏗️native-build/💾️storage/👁️presence/🟦️.ts`
- `F/🏃️process/📦️artifacts/🏗️native-build/💾️storage/👁️presence/🧪️tests/🔣️.json`
- `F/🏃️process/📦️artifacts/🏗️native-build/💾️storage/👁️presence/🧪️tests/🟦️.test.ts`
- `F/🏃️process/📦️artifacts/🏗️native-build/💾️storage/👁️presence/🧬️schema/🔣️.json`

### quantity (WANTED)

- `F/⚙️runtime/🗣️language/🔢️quantity/🟦️.ts`
- `F/⚙️runtime/🗣️language/🔢️quantity/🦀️.rs`
- `F/⚙️runtime/🗣️language/🔢️quantity/🧪️tests/🔣️.json`
- `F/⚙️runtime/🗣️language/🔢️quantity/🧪️tests/🟦️.ts`

### registry-labels (PARTLY)

- `F/🏃️process/🧰️tools/🧪️tests/📖️registry/list-labels.json`

### toolchain-diagnosis (WANTED)

- `F/🏃️process/🏗️build/🧰️toolchains/🧪️tests/🩺️diagnosis/🔣️.json`
- `F/🏃️process/🏗️build/🧰️toolchains/🧪️tests/🩺️diagnosis/🟦️.ts`

### cache-model (WANTED)

- `F/🏃️process/📦️artifacts/💾️cache/📋️model/🧪️tests/🔣️.json`
- `F/🏃️process/📦️artifacts/💾️cache/📋️model/🧪️tests/🟦️.test.ts`

### foreign-mounts (WANTED)

- `F/🏃️process/💿️image-detach/🧪️tests/🕳️foreign-mounts/🐍️.py`
- `F/🏃️process/💿️image-detach/🧪️tests/🕳️foreign-mounts/🟦️.ts`

### test-program (PARTLY)

- `F/🏃️process/🔖️identity/🧪️test-program/🔣️.json`
- `F/🏃️process/🔖️identity/🧪️test-program/🦀️.rs`

### short-base (PARTLY)

- `F/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🧪️tests/route.test.ts`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🧪️tests/🐍️route.py`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🧪️tests/🧫️fixtures/route.json`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🧭️route/🟨️.d.mts`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🧭️route/🟨️.mjs`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🧭️route/🦀️.rs`

### warden-runtime (UNSURE)

- `F/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/⌨️main/🎛️runtime/🟦️.ts`
- `F/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/⌨️main/🚀️launch/🔣️.json`

### warden-launcher (UNSURE)

- `F/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🚀️launcher/🐍️.py`
- `F/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🚀️launcher/🔣️.json`
- `F/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🚀️launcher/🟦️.test.ts`

### open-patience (PARTLY)

- `F/🏃️process/🔒️leases/🧪️tests/⏳️open-patience/🟦️.ts`
- `F/🏃️process/🔒️leases/🧪️tests/🧫️fixtures/⏳️open-patience.json`

### build-root (UNSURE)

- `F/🏃️process/🏗️build/📸️checkout-snapshot/🪞️build-root/🏷️name/🟦️.ts`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🪞️build-root/🟦️.ts`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🪞️build-root/🧪️tests/🔣️.json`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🪞️build-root/🧪️tests/🟦️.ts`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🪞️build-root/🧬️schema/🔣️.json`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🪞️build-root/🩹️apply/🟦️.ts`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🪞️build-root/🩹️apply/🧪️tests/🐍️.py`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🪞️build-root/🩹️apply/🧪️tests/🔣️.json`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🪞️build-root/🩹️apply/🧪️tests/🟦️.ts`

### computed-imports (UNSURE)

- `F/🏃️process/🔌️providers/🎲️computed-imports/🔣️.json`
- `F/🏃️process/🧰️tools/🎭️playwright/🎲️computed-imports/🔣️.json`

### lent-waiter (PARTLY)

- `F/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🔼️upgrade/🫳️lent-waiter/🔣️.json`
- `F/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🔼️upgrade/🫳️lent-waiter/🟦️.test.ts`

### bun-home (WANTED)

- `F/🏃️process/🧪️testing/🟨️bun/🏠️home/🌱️children/📜️script.ts`
- `F/🏃️process/🧪️testing/🟨️bun/🏠️home/👁️view/📜️script.ts`
- `F/🏃️process/🧪️testing/🟨️bun/🏠️home/📜️script.ts`
- `F/🏃️process/🧪️testing/🟨️bun/🏠️home/🟦️.ts`
- `F/🏃️process/🧪️testing/🟨️bun/🏠️home/🧪️tests/🔣️.json`
- `F/🏃️process/🧪️testing/🟨️bun/🏠️home/🧪️tests/🟦️.ts`
- `F/🏃️process/🧪️testing/🟨️bun/🏠️home/🧬️schema/🔣️.json`

### file-claims-deferred (WANTED)

- `F/📁️filesystem/🏷️file-claims/📮️deferred/🦀️.rs`

### checkout-snapshot-tests (PARTLY)

- `F/🏃️process/🏗️build/📸️checkout-snapshot/🧪️tests/damaged-reuse.json`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🧪️tests/damaged-reuse.py`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🧪️tests/damaged-reuse.test.ts`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🧪️tests/short-names.json`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🧪️tests/short-names.py`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🧪️tests/short-names.test.ts`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🧪️tests/stage-owner.json`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🧪️tests/stage-owner.test.ts`

### bun-scratch (PARTLY)

- `F/🏃️process/🧪️testing/🟨️bun/🧹️scratch/🧪️tests/🐍️.py`
- `F/🏃️process/🧪️testing/🟨️bun/🧹️scratch/🧪️tests/🔣️.json`
- `F/🏃️process/🧪️testing/🟨️bun/🧹️scratch/🧪️tests/🟦️.test.ts`

### generation-stamps (PARTLY)

- `F/🏃️process/🏗️build/📸️checkout-snapshot/🔏️stamps/📦️packages/🦀️rust/Cargo.toml`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🔏️stamps/📦️packages/🦀️rust/📋️project.json`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🔏️stamps/🚪️worker/🦀️.rs`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🔏️stamps/🟦️.ts`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🔏️stamps/🦀️.rs`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🔏️stamps/🧪️tests/route.test.ts`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🔏️stamps/🧪️tests/🐍️.py`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🔏️stamps/🧪️tests/🔣️.json`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🔏️stamps/🧪️tests/🦀️.rs`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🔏️stamps/🧬️schema/🔣️.json`

### ask-first (PARTLY)

- `F/🏃️process/🪓️termination/🤝️ask-first/🦀️.rs`
- `F/🏃️process/🪓️termination/🤝️ask-first/🧪️tests/🟦️.ts`
- `F/🏃️process/🪓️termination/🤝️ask-first/🧪️tests/🦀️.rs`
- `F/🏃️process/🪓️termination/🤝️ask-first/🧪️tests/🧫️fixtures/🔣️cases.json`

### job-limit (PARTLY)

- `F/🏃️process/🪓️termination/🧱️job-limit/🍎️darwin/🦀️.rs`
- `F/🏃️process/🪓️termination/🧱️job-limit/🐧️cgroup/🦀️.rs`
- `F/🏃️process/🪓️termination/🧱️job-limit/📦️packages/🦀️rust/Cargo.toml`
- `F/🏃️process/🪓️termination/🧱️job-limit/🦀️.rs`
- `F/🏃️process/🪓️termination/🧱️job-limit/🧪️tests/🔣️.json`
- `F/🏃️process/🪓️termination/🧱️job-limit/🧪️tests/🟦️.ts`
- `F/🏃️process/🪓️termination/🧱️job-limit/🧪️tests/🦀️.rs`
- `F/🏃️process/🪓️termination/🧱️job-limit/🪟️windows/🦀️.rs`

### snapshot-texts (PARTLY)

- `F/🏃️process/🏗️build/📸️checkout-snapshot/📖️texts/🔣️.json`

### admission-fixtures (PARTLY)

- `F/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🥇️first-asks/🧪️tests/🔣️.json`
- `F/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/⌛️deadlines/pending-cancellation.tsv`
- `F/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/⌛️deadlines/tempfail-windows.tsv`
- `F/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/⌛️deadlines/unix-request-write.tsv`
- `F/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/📈️growth/shrunk-grant.json`
- `F/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/📈️growth/tolerance.json`
- `F/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/📈️growth/unknown-sample.json`
- `F/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🔣️compiler-selection.tsv`
- `F/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧱️danger-solo/stall-rescue.json`
- `F/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧱️danger-solo/stall-rescue.py`
- `F/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧱️grant-timeout/held-admission.json`
- `F/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧱️grant-timeout/held-admission.py`

### private-key (WANTED)

- `F/🏃️process/🏗️build/📸️checkout-snapshot/🔑️private-key/🟦️.ts`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🔑️private-key/🧪️tests/🐍️.py`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🔑️private-key/🧪️tests/🔣️.json`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🔑️private-key/🧪️tests/🟦️.ts`
- `F/🏃️process/🏗️build/📸️checkout-snapshot/🔑️private-key/🧬️schema/🔣️.json`

### cold-pricing-oracle (UNSURE)

- `F/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🦀️cargo-grant/🐍️oracle/peak-hint-cold.py`

### suite-birth (WANTED)

- `F/🏃️process/🧪️testing/📥️invocation/🎫️suite-birth/🟦️.ts`
- `F/🏃️process/🧪️testing/📥️invocation/🎫️suite-birth/🧪️tests/🔣️.json`
- `F/🏃️process/🧪️testing/📥️invocation/🎫️suite-birth/🧪️tests/🟦️.ts`

### start-cap-test (PARTLY)

- `F/🏃️process/🏗️build/🌡️host-capacity/🧶️reshape/🧪️tests/🏁️start-cap.json`

### host-name (PARTLY)

- `F/🏃️process/🔖️identity/🧪️tests/🏷️host-name/🔣️.json`
- `F/🏃️process/🔖️identity/🧪️tests/🏷️host-name/🟦️.test.ts`
- `F/🏃️process/🔖️identity/🧪️tests/🏷️host-name/🦀️.rs`

### reinstall-optout (WANTED)

- `F/🏃️process/🧪️testing/🔒️reinstall-optout/📜️script.ts`
- `F/🏃️process/🧪️testing/🔒️reinstall-optout/🟦️.ts`
- `F/🏃️process/🧪️testing/🔒️reinstall-optout/🧪️tests/🐍️.py`
- `F/🏃️process/🧪️testing/🔒️reinstall-optout/🧪️tests/🔣️.json`
- `F/🏃️process/🧪️testing/🔒️reinstall-optout/🧪️tests/🟦️.ts`

### own-process (WANTED)

- `F/🏃️process/🧪️testing/🫧️own-process/🟦️.ts`

### zombie-and-signal (PARTLY)

- `F/🏃️process/🔖️identity/🧪️tests/recorded-signal.json`
- `F/🏃️process/🔖️identity/🧪️tests/recorded-writer.json`
- `F/🏃️process/🔖️identity/🧪️tests/🧟️zombie-grant/🦀️.rs`

### dynamic-import-fixture (PARTLY)

- `F/🏃️process/🧪️testing/🧩️extracted-function/🧪️tests/🧫️fixtures/🚪️dynamic-import.ts`

### boot-anchor (OVERTAKEN)

- `F/🏃️process/🔖️identity/⚓️boot-anchor/🟨️.d.mts`
- `F/🏃️process/🔖️identity/⚓️boot-anchor/🟨️.mjs`
- `F/🏃️process/🔖️identity/🧪️tests/⚓️boot-anchor/🔣️.json`
- `F/🏃️process/🔖️identity/🧪️tests/⚓️boot-anchor/🟦️.ts`
- `F/🏃️process/🔖️identity/🧪️tests/⚓️boot-anchor/🦀️.rs`

### boot-identity-test (OVERTAKEN)

- `F/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🧪️tests/boot-identity.json`
- `F/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🧪️tests/boot-identity.test.ts`

### capacity-gate-tests (PARTLY)

- `F/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🧪️tests/native-record-extents.json`
- `F/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🧪️tests/native-record-extents.test.ts`
- `F/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🤝️handover/🧪️tests/identity.test.ts`

### pid-reuse-fixture (UNSURE)

- `F/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/♻️pid-reuse/🔣️.json`

### warden-ledger (PARTLY)

- `F/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/📥️ledger/🔣️.json`
- `F/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/📥️ledger/🟦️.test.ts`

### warden-tests (PARTLY)

- `F/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🤝️handover/🧪️tests/successor-diagnostics.json`
- `F/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🤝️handover/🧪️tests/successor-diagnostics.test.ts`
- `F/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/alarm-tail.json`
- `F/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/alarm-tail.test.ts`
- `F/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/alarm-writer.json`
- `F/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/observed-ancestors.json`
- `F/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/observed-ancestors.test.ts`

### capacity-override (PARTLY)

- `F/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🧪️tests/🚦️override/🔣️.json`
- `F/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🧪️tests/🚦️override/🟦️.test.ts`
- `F/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🧪️tests/🚦️override/🦀️.rs`

### pty-fixture (UNSURE)

- `F/🖱️ui/⌨️tui/🚇️pty/🧪️tests/launch-channel-read.json`

