# Items 3, 4, 5 for the next install (scratch clone only)

Workspace: `/private/tmp/claude-501/s/987926394926/scratchpad/next-install/clone`. Nothing was written in `/Users/ueli/Documents/semio`. No git command changed anything.

## (3) The group server runs only promoted natives

- `💻️client/🔌️mcp/📥️installation/🟦️.ts` (**this file is shared** with the publication/adoption agent, so my edit is minimal): new pure rule `nativeLocalStageV1(machine)`. Only a machine outside a fleet stages its own build onto its local daemon. `stageNativeDaemonAfterInstallV1` now asks this rule instead of `nativeReleaseOriginV1`. Result: an install on `<group>-server` still publishes its native (`publishNativeAfterInstallV1`, unchanged) but never stages it onto its own replica and never restarts it. The server adopts a native only once it is promoted. Workers keep trialling published natives on their own upgrade timer, as before. The message explains this in EN and DE. Docstrings changed: `nativeReleaseOriginV1` no longer says it "puts the native under its own fleet daemon".
- `📥️installation/🧬️schema/🔣️.json` (shared, one `$def` added): `LocalStageCase`.
- `📥️installation/🧪️tests/🚚️local-stage.json` (new): language-agnostic vectors (server, worker, other group's server, outside a fleet).
- `📥️installation/🧪️tests/🚚️local-stage.test.ts` (new): validates the vectors with Ajv and the own validator, checks them against an SQLite oracle, and runs a real install flow for server, worker and no fleet. The server publishes and leaves `native/repo` absent, the worker does neither, and outside a fleet the build is staged.
- `📥️installation/🧪️tests/🏛️release-origin.test.ts` (shared, minimal): the server no longer stages; the worker gets one "server of the group" line instead of two.
- Note: the new sha256 of `📥️installation/🟦️.ts` also contains the other agent's concurrent edits in the clone (`publishNativeAfterInstallV1(..., output)` and `nativeReleaseMembersV1`).

## (4) Start watch and healer

Boot shim `🥾️entry/🐚️.sh` (installed as `boot.sh`):
- A start that writes no `state.json` of its own pid within `SEMIO_BOOT_WATCHDOG_SECONDS` (90) is a start hang. The shim counts consecutive hangs and asks `start_verdict <darwin> <protected> <hangs>`, which can be called as `boot.sh start-verdict`:
  - `consent-pending` (macOS, worktree below Documents, Desktop or Downloads): the shim writes a valid `EntryState` into `state.json` with `phase: consent-pending`, its own pid, `nextMs` and an EN/DE reason. It notes this once in `shim.txt` and the log and tries no other runtime (no more repo, bun or boot.prev cycling). The EN/DE notice names the exact binary that is blocked (the runtime path, e.g. the launcher at its install location) and the exact folder that needs the consent (`$HOME/Documents`, `Desktop` or `Downloads`, plus the worktree). It then waits passively and looks again every `SEMIO_BOOT_CONSENT_RECHECK_SECONDS` (**300**, policy `consentRecheckSeconds`) with one quiet start: no "starting" note and no repeated report.
  - `retry` (elsewhere): the next runtime is tried, with an EN/DE note "hang n of N".
  - `start-hung`: after `SEMIO_BOOT_HANG_LIMIT` (3) hangs in a row, the same parking happens with `phase: start-hung`, reported once, with re-checks every `SEMIO_BOOT_HUNG_RECHECK_SECONDS` (1800, policy `hungRecheckSeconds`).
  - A start that shows life ends the episode (counter and report are reset), so a later hang is reported again.
- Schema first: `🥾️entry/🧬️schema/🔣️.json` gains `EntryState.phase` + `consent-pending`, `start-hung` (documented as written by the shim), `StartWatch` const policy `{watchdogSeconds 90, consentRecheckSeconds 300, hungRecheckSeconds 1800, hangLimit 3}`, `StartWatchCase`, and `Fixture.startWatch` (required). Tests check that the shim defaults equal the policy (TS and Python).
- `🥾️entry/🟦️.ts`: the `EntryStateV1` phase union and its docstring.
- Fixture `🥾️entry/🧪️tests/🧫️fixtures/🔣️.json`: 9 `startWatch` vectors. Oracle `🥾️entry/🧪️tests/🐍️.py` plays them and checks the shim defaults (validated with the third-party `jsonschema`). I also fixed a failure in this oracle that is in the live tree too: the manifest now includes the installed `🧩️gate-closure/🟨️.mjs`, so the oracle exits 0 again.
- New test `🥾️entry/🧪️tests/⏳️start-watch/🟦️.ts` runs the real shim with fakes:
  - The fixture verdicts come from `boot.sh start-verdict`, and the defaults equal the policy.
  - **A consent granted while the shim waits leads to a normal start at the next quiet look** (coordinator change a): there is one consent report, the launcher is started exactly twice (the hang, then the re-check), no other runtime is tried, and `state.json` ends as `running`, written by the started program.
  - **A hanging start becomes consent-pending without looping**, and its notice contains the exact launcher path and `$HOME/Documents` in EN and DE: the launcher is started 2–3 times in 9 s (quiet rechecks), no other runtime is started, exactly one report and two log lines, and `state.json` is valid `EntryState` with `phase consent-pending` and `pid` = the shim.
  - Outside the consent case there are 2 "next runtime" notes, then **one** `start-hung` report and quiet rechecks after it; `state.json` is valid.
  - **A slow but progressing start survives**: it writes `state.json` after 1 s, the watchdog is 2 s, and there is no hang note. A start that shows life ends a consent episode, so the next hang is reported again.
- `🥾️entry/🧪️tests/🍎️launcher-first/🟦️.ts`: the old watchdog test expected bun to be tried after the launcher hung. It now expects consent-pending and no other runtime.
- Boot version (coordinator change c): `bootVersionV1` stays at **57** in the clone's `🟨️.mjs` (live: 56). It is the one bump shared with the adoption agent. I did not touch `🟨️.mjs` and did not bump it again.
- Windows `🔵️.ps1` has no start watchdog at all. The consent case is macOS-only, so it is unchanged.

Fleet healer (`🧷️sidecars/🚑️healer`):
- Loop rule (`🔁️loop`): new states `consent-pending` (operator only, never restarted, **reported once while it lasts**), `start-hung` (restarted with cool-down), and `start-hang-limit`. Restarts of a hung start are counted without an expiring window, and after the policy value `maximumStartHangs` (2) the healer stops with **one** report. EN/DE messages are added. The schema, `🟨️.mjs`, the Rust twin `🦀️.rs`, the Python oracle and the `.d.mts` (which now also lists the missing `sync-held`) are updated. 7 new fixture vectors.
- Plan (`🟨️.mjs`, Rust twin `🦀️.rs`, oracle): new `healStartHangV1` with the policy value `startHangPhases`. A peer whose boot phase is one of these gets no `restart-replica`, `restart-wedged`/`rebaseline` or `escalate` from the plan. `healRoundV1` also excludes it from `direct-restart`: its roster entry goes stale because no daemon runs its sidecar, which otherwise produced hourly directed restarts. 1 new plan fixture case.
- New round test in `🔁️loop/🧪️tests/🟦️.ts` with entries that go stale for real:
  - The consent peer gets 0 restarts and 1 report.
  - The hung peer gets exactly `maximumStartHangs` restarts, then 1 `start-hang-limit` report, and nothing more at +93 min, +25 h and +80 h. No escalate and no direct-restart.

## (5) Seal recheck

- `🔁️replica/🏃️daemon/🦀️.rs`: new `seal_recheck_due()` and `SealRecheck`. A daemon that started receive-only because `semio_framework_replica_native::sealed(store, code_digest)` was false asks again every `sealRecheckMilliseconds` (pace, 60 000), only while the store answers. Each look runs on its own thread with at most one in flight, so a hanging store never holds the loop. Once the seal is there, `replica.unsealed = false` (the follow recomputes `receive_only` from it) and the daemon emits one `sealed` notice. It is wired in `turns()` as the lap step `seal-recheck`, right after the store probe.
- `🏃️daemon/🧬️schema/🔣️.json`: `Pace.sealRecheckMilliseconds`, the `SealRecheck` definition and the `Notice.event` `sealed`. `📖️texts/🔣️.json`: `daemon.sealed` (EN/DE), and `daemon.unsealed` now says "until the store holds its seal".
- Tests:
  - `🧪️tests/🔏️seal-recheck.json` (7 vectors) is played by Rust and by `seal-recheck.test.ts` (Ajv and an SQLite oracle, plus checks of the loop wiring and the texts).
  - The Rust test `an_unsealed_daemon_leaves_receive_only_once_the_store_becomes_readable_and_holds_its_seal` uses a real store whose `sealed.json` is first unreadable (mode 000, still receive-only, no second look before the period) and then readable with the seal. The daemon leaves receive-only, says it once in EN and DE, and never looks or speaks again.

## Changed files (base = live tree, new = clone)

| path | base sha256 | new sha256 |
|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🟦️.ts` | `7bb913385e7056e659db15fec8f260575411fbd4088f486e750f3647aee1348a` | `eb503cf823484ee825feec673a69b367ed6a67b2630dfd076e81dea43b6f0650` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️schema/🔣️.json` | `7453346a12aaa7fa2733f481e1903a0da75a0f027051d5f24e1cd988080c4086` | `1ff8b02be47f5860551113d82d8e058bd9d5ee1012801ab3251b80a5ad757896` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧪️tests/🏛️release-origin.test.ts` | `4ad32d59b01a42e60eaab60e46d3e4206e464d13979317d48a78bad55b990169` | `748254c80b306798a925ef75db209afb51ace9bb4bffbebde01822412f35544c` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧪️tests/🚚️local-stage.json` | `new` | `f7a3938d8b33b0306bed1c5643665dd24ddd7112e59a7f40c224efe43fe3e2dd` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧪️tests/🚚️local-stage.test.ts` | `new` | `5fbfd8f94920fc78b7d711733e7cc84431eb11bce8559ce06ed1e1f3a688724e` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🏃️daemon/🦀️.rs` | `a423b9304895b198ef7f2700b0d24addded67cd5555bd8df0f56de605e959032` | `5cfcad78519100300b457c88fca8370055f801357898d2d2b46496198f606047` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🏃️daemon/🧬️schema/🔣️.json` | `8118bd1894a65c209e991f5b5e277a08c2094554bcb01d244e6909436215c0d2` | `83202f4c6e6debf6439f45517c719bbbfe00e12f662cd99fdafcb8260f3db2cb` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🏃️daemon/📖️texts/🔣️.json` | `a7258cd11a8a51ae9950b22368088f6c9f371f7fcf02c98ca92987d46a4fa7f8` | `19bb142cef6318049e7302dcd67c095126d7edbfe37af5e9a6887e5f8e17ded8` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🏃️daemon/🧪️tests/🦀️.rs` | `70cbd60f0f4ee2055239a5c7ff3116ae6b6a4a9591c28999eda8e4f3553cd635` | `da4ada81728e52c63ae96b7d7d652020256c604dac9eea5e71ff4d9239b377de` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🏃️daemon/🧪️tests/🔏️seal-recheck.json` | `new` | `b83af527f858d5643ecd6d53db3490367d6b97da60c82f569e1713955f5ec931` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🏃️daemon/🧪️tests/seal-recheck.test.ts` | `new` | `5b5a1bb2cf643bab70fe6dd7c6e2a3bd1d075caff2275c0a0711f4700da35390` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🐚️.sh` | `f25be6a479287ebbfdde5599295643887b4b78cecf9a8ad86932fc34d163961f` | `3cd1f7b3014ce1547371db5b6af27636f5188a408bd7c16514df1d45c0082997` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🧬️schema/🔣️.json` | `0dbcad67a3d1fb4c9c51b1b0ad195c22f7a6bef4dce73c00c061856bae1a5caf` | `96377cbc8f8c95dbb3ddabaebed1c092c3a70e09434375693ad03f28e9defde1` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟦️.ts` | `3e87c93f9ff1ddfe5e60c2bee8cdb052d247bb138b603e7a09714e25c9846fd8` | `158068a56eb7eb95f1fc855fbd181c7af731b2813afa8a38477b7cb1401ace35` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🧪️tests/🧫️fixtures/🔣️.json` | `4188a054f1cc2f3d13469174639279c9fde1cbedbce9f19a0de980062d68ed64` | `6a2f0dfea3d3e2eb9a1cb0add31c7833837a36508b8ba183fd0c4dfd73b17a20` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🧪️tests/🐍️.py` | `813a04653a6ccdcda041be01edbdc34e922c23ef6d86718d4860108caa420ac4` | `a6e04dc89b9693a251a8a7390eac32ec19f82b8eea9e0f011129f8a7ea351bf5` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🧪️tests/🍎️launcher-first/🟦️.ts` | `34b099e5f6c4cd30f0ef9a3cd46bb6095fcb831bbf0d0270f98d31f674b23a8c` | `4cde244e3b78b066d540139d870e4254415478b22ab3041b16dcaa0606df2ad6` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🧪️tests/⏳️start-watch/🟦️.ts` | `new` | `60e3b3a8c9420fe72029dcf0a5a396cea445e3b85b2915ac2480aa6de73d7506` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🟨️.mjs` | `2952ffd64438550980e8951a2b6004675d2448925db552c8167087bd5ecda591` | `e6706272915ac845e4249aea8fe70d086c48941df4fa89a49f857d76c61ee470` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🟨️.d.mts` | `7c4fc5f26b402d0fb9515b40dca03e2f3e60c1d9b0fcc509640ea223f340b4ab` | `d0bff70fd77c5a50fa066f7948cfdecc05d6a2de019e4befd128b0d5446f025d` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🦀️.rs` | `77041493bd33e28e5994246c52ed351989cb478e0cc9044e140b9fe085b50f94` | `ea4a940577548d9b2b4b53b103a140e4e3c2d0cb766b563196387979a720c505` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🧬️schema/🔣️.json` | `780f71d14634e9521601dec1147100d211811f9575a1b0dd69aa618cae6873e3` | `f0e4f4975e90d5e4bca8dcdcd6b940f73609f07e3308495e59d3479a912d0da5` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🧪️tests/🐍️oracle/🐍️.py` | `5aff97d0f8dccabd02893fdebdf0f2e58e3075846662337a315d2e6bd5f286f3` | `e78f4c69d7695ea7b368fca346c3bbb6ebaccea632b3674aa56b7327f58a2801` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🧪️tests/🧫️fixtures/🔣️.json` | `14b0039e473fdbfec9e146597928b2c98c414d1dc922f4e7af197823a05caf72` | `ffd3cfe8df09414e944986e1a4a7b26630bd1f777c7d4366be4be73ca8e132b6` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🔁️loop/🟨️.mjs` | `7be88b2462df75071fef386ef7975b4d52b394c5c55043604da3a568ea05bd3f` | `710ee715432085604038483df11b15d5bf2983b3dee5b67e9573a2591ee55714` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🔁️loop/🟨️.d.mts` | `53d9c4a2874aedb29a19c9e60f7bffde9ee9525067dde8f4ec0f06a386417489` | `0d3f3bd9c5ed237ac8de7d582a8a3e0624a36db470f59a840c7799fd48810680` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🔁️loop/🦀️.rs` | `2c6fe5570e1a7474e9181ca36c04837d33139110db70a677fcfae5f03e7a4db7` | `dda73042584c963388f5a52d7cb64b25fb57300f809206b28204ee963b90960b` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🔁️loop/🧬️schema/🔣️.json` | `62476fe95034ea28df862f0e3d17875ba1842338de3e2cd3d3ca392d50c2bc63` | `361bcf47325603efb3802e860ca412ed56a8ed3523cb827e12df72092c5aa765` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🔁️loop/🧪️tests/🐍️.py` | `7a0ac4ed5f1b354589697d0abb8471f02bf271282010ccd1e0cbb7268c0f4a26` | `cc87b7560967c04f2fa37f276c5c0260f3709aa38fd8a3beb5e59e7af2aa46ba` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🔁️loop/🧪️tests/🧫️fixtures/🔣️.json` | `9c38a0fd812a1dbf53feac10226b608003ad60665f101bde50d235fbb0a93cb8` | `616b0a2443d29d51de1f8361207835902d384acda6d9e01c1000ec6255a482f0` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🔁️loop/🧪️tests/🟦️.ts` | `4d37c1869f264a4004e363465604c110bcc95fe57f04996cd4cecd3aed7c0331` | `6a69179172788816d5d8d4c45e05a83f50af4ff342f5db580e3bced94ee625b9` |

The full list of paths is also in `items345-tools/files.txt`. Every path is at most 181 characters.

## Test results (clone, 2026-12-21)

Rust (`cargo test --manifest-path`, `CARGO_TARGET_DIR=/Users/ueli/.cache/semio/next-install-target`, scoped to one crate each):
- `🏃️daemon` (semio-framework-replica-daemon): **67 passed, 0 failed**. This includes `the_seal_recheck_vectors_hold_for_the_daemon` and `an_unsealed_daemon_leaves_receive_only_once_the_store_becomes_readable_and_holds_its_seal`.
- `🧷️sidecars` (healer and loop twins): **23 passed, 0 failed**. This includes `healer::tests::the_rules_of_the_healer_give_the_plans_leases_and_assignments_of_the_fixture` and `healer::loop_rule::tests::the_verdicts_of_the_loop_rule_give_the_fixture`.
- `🥾️entry`: **5 passed, 0 failed** (validates the extended fixture against the schema).

Bun (`/Users/ueli/Library/Caches/semio/runtimes/bun/…/bun test`):
- After the coordinator changes: `🥾️entry/🧪️tests/⏳️start-watch/🟦️.ts` (now 5 tests, including the granted-consent test) and `🍎️launcher-first/🟦️.ts` (8): **13 passed, 0 failed**. The entry Rust crate reran: **5 passed**. The entry oracle reran: "all vectors agree" (it also checks `consentRecheckSeconds < hungRecheckSeconds` and the shim defaults). `sh -n` and the strict parse of the changed entry TS files pass.
- All of `🥾️entry/🧪️tests` (15 files): 135 passed, 3 failed. All 3 failures are in `🔬️real-module.ts` and predate this change. That test links only the repo modules into its scratch worktree, so `sealCodeV1` refuses with `incomplete-tree:…/🎟️mcp.ts imports 🧰️framework/🛍️products/💻️os/…/🔣️.json`. The third failure then times out. These failures do not involve the shim, the state or the healer.
- `🚑️healer`: `🔁️loop/🧪️tests/🟦️.ts`, `🧪️tests/🟦️.ts` and `🧾️failure-text.test.ts`: **46 passed, 0 failed**. This includes the new round test ("N hangs stop the healer with one report", consent reported once and never restarted).
- `🏃️daemon/🧪️tests`: `seal-recheck.test.ts`, `pace.test.ts` and `retirement.test.ts`: **6 passed**.
- `📥️installation/🧪️tests`: `🚚️local-stage.test.ts`, `🏛️release-origin.test.ts`, `native-daemon.test.ts`, `publish-native.test.ts`, `graph-service.test.ts`, `🛤️layout.test.ts`, `🚪️dispatcher` and `🧹️retirement`: **16 passed, 0 failed**.
- `📥️installation/🧪️tests/🟦️.ts`: 4 failures, all predating this change or caused by the environment:
  - the esbuild service stalled under host load and stopped (2 tests);
  - the clone has no root `📋️project.json`;
  - the test sandbox cannot resolve the dynamic `import("../../../📚️library/…/🪪️identity/🟦️.ts")` of the installer. That line was already in the live file; the test stubs `stageNativeDaemonAfterInstallV1`.

Python oracles (standard library, plus the third-party `jsonschema` where installed):
- `🥾️entry/🧪️tests/🐍️.py`: "all vectors agree", exit 0 (it exits 1 in the live tree; the gate-closure manifest gap is fixed).
- `🚑️healer/🧪️tests/🐍️oracle/🐍️.py`: exit 0.
- `🚑️healer/🔁️loop/🧪️tests/🐍️.py`: exit 0.

Strict parse (`node --experimental-vm-modules`, `stripTypeScriptTypes(…,{mode:"transform"})` + `vm.SourceTextModule`, script `items345-tools/strict-parse.mjs`):
- **ok** for all 10 changed `.ts`/`.mjs` files: installation `🟦️.ts`, `🚚️local-stage.test.ts`, `🏛️release-origin.test.ts`, `seal-recheck.test.ts`, entry `🟦️.ts`, `⏳️start-watch/🟦️.ts`, `🍎️launcher-first/🟦️.ts`, healer `🟨️.mjs`, loop `🟨️.mjs`, loop `🧪️tests/🟦️.ts`.
- The two `.d.mts` declaration files cannot become runnable modules: `const` without an initializer fails in the live tree too. They parse cleanly as declarations with the TypeScript parser (`items345-tools/declaration-parse.mjs`).
- `sh -n` on `🐚️.sh`: ok.

## Coordination notes

- Shared files with the publication/adoption agent: `📥️installation/🟦️.ts`, `📥️installation/🧬️schema/🔣️.json` and `📥️installation/🧪️tests/🏛️release-origin.test.ts`. My edits are minimal: one rule, one guard line and its message, one `$def`, and the server staging expectation.
- `boot.sh` changes only reach machines with a boot version bump. `bootVersionV1=57` already in the clone's `🥾️entry/🟨️.mjs` (other agent) covers it.
