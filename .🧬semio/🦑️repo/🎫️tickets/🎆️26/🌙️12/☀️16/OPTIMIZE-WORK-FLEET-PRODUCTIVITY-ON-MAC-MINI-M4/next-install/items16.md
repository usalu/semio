# Items 1 and 6 of the next install: workers adopt the promoted native release, withdrawal and keep-promoted pruning

Prepared and tested only in the scratch clone `/private/tmp/claude-501/s/987926394926/scratchpad/next-install/clone` (2026-12-21). Nothing was written to `/Users/ueli/Documents/semio`. No git commands, tickets or signing trust were touched. All paths in the list below are relative to the repository root. "base (live tree)" is the sha256 of the file in `/Users/ueli/Documents/semio` when this note was written; `new` means the file is new.

## What changed, in short

**(1) Adoption instead of building on workers**
- A fleet worker is a machine where `nativeReleaseOriginV1` is false. In the release producer (`buildFrozenRepoReleaseV1`), before any green adoption or compile, the worker now runs `adoptPromotedNativeForWorkerV1`. It reads the records of its target in `<store>/v1/native/<target>/`.
- The rule (shared vectors, TS + Python oracle):
  - Only records that are promoted (the promotion proof holds) and not withdrawn are candidates, newest first.
  - The first candidate is adopted whose `release.json` members are intact: the receipt sha, the binary bytes, and a dispatcher bound by `verifyNativeReleaseReceiptV1`.
  - Its `native-inputs.json` must name the receipt's source cut.
  - And `readyNativeInputDigestV1(workerRoot, inputs) === inputs.digest` must hold.
  - Otherwise the worker builds as before. The existing `nativeReleaseOriginV1` gates keep that build local and unpublished.
- The adopted pair is signed by the worker itself with the existing `signedReleaseBinaryV1`. That function checks that the copy has the receipt's bytes, then runs `codesign --force` with the machine identity and re-receipts the signed bytes.
  - The signature is then proven by the existing check `releaseArtifactSigningV1().verify`, which uses the worker's own pin.
  - The new receipt is checked by `verifyNativeReleaseReceiptV1`.
  - The result is published into the release output through `stageVerifiedArtifactsV1`, under the same owner as a build. The install door and the dispatcher's `SEMIO_INSTALL_SIGNING_REQUIREMENT` then see a binary signed by this machine, with a verified receipt.
  - Native inputs are recorded for the signed binary.
- **Producer side:**
  - The partition compile collects the dep-info of every unit from the Cargo provenance, plus the `rerun-if-changed` lines from each build script's `<out_dir>/../output`.
  - The native fallback build reads the `<name>.d` files that Cargo writes beside `repo` and `repo-dispatch` (in `t/release`, else `b/release`). Those files hold all local units plus the build-script rerun paths.
  - After `stageFrozenRepoReleaseV1`, `recordReleaseInputsV1` writes `<output>/../native-inputs/<signed sha256>.json`. It is written beside the output folder, not inside it, like the green contract record. This way the shared release bundle's artifact list, and with it the green payload keys, is unchanged. Recording never fails the release; it says bilingually why a release stays non-adoptable.
- **Publication side:**
  - `publishNativeAfterInstallV1(…, released)` passes the generation's `release-source.json`, its dispatcher and the recorded inputs. The receipt must bind the binary and the inputs must name the receipt's source.
  - `publishNativeV1({release})` copies them into the record directory and writes `release.json` (`RecordRelease`: sha256 of receipt, dispatcher and inputs), all in the same atomic rename.
  - `native.json` keeps its exact shape. Every deployed daemon, whose closed `Record` schema rejects unknown members, still reads new records. The fleet needs no migration.
- **Sibling interface:**
  - `readyNativeInputRecordV1({root, source, sources})` and `readyNativeInputDigestV1(tree, inputs)` are **not** in the clone yet.
  - Production loads them by a dynamic import of `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🦀️native-source/🟦️.ts`.
  - While they are absent: no inputs are written, and adoption answers `noReadiness`, so workers build as today.
  - Tests use a clearly marked stub, `…/🧾️native-inputs/🧪️tests/🧰️ready-stub.ts`.

**(6) Withdrawal and pruning**
- New verb: `node boot.mjs withdraw --sha256 <sha> --reason <text> [--by <origin>] [--target t] (--store p | --worktree w)`. Twins: Rust `withdraw` and JS `withdrawNativeV1`.
  - It writes `withdrawn.json` (schema `Withdrawal`: reason of 1–512 characters, by, time) next to the record, by a rename.
  - A withdrawn record is never promoted: `promote` and `promoteNativeV1` refuse it in EN/DE, and `promote_running` and `promoteVerifiedNativeV1` skip it.
  - It is never staged by the upgrade rule, and never adopted.
  - A daemon running a withdrawn binary is staged back to the newest promoted record (new fixture rows).
- Pruning (`kept` / `nativeKeptV1`, `PruneCase` rows) keeps the newest `keep` records plus the newest promoted record that is not withdrawn. Tonight's case, where keep-4 removed the promoted b39454b6 after four unpromoted publications, is now a test in Rust and in TS.
- The boot program changed, so `bootVersionV1` is now 56→57. **Merge note:** if the boot-supervisor sibling also raises it, the combined file needs one bump above both.

## Files (base sha256 of the live tree → new sha256)

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🔄️native/🧬️schema/🔣️.json`
  - base (live tree): `d7d02cff2cc47c36fb29de1f57ec0069f463efd94719fcb4966837b16e5d6f9a`
  - new: `4b6c10a39a4ecaa9e3e2d07b66b9aca5efa683d3c4cdbc6e87164f9e88d171c9`
  - `Publication.release` (file names `release.json`, `release-source.json`, `repo-dispatch`, `native-inputs.json`, limits) and `Publication.withdrawal`; new definitions `RecordRelease` (release.json), `NativeInputs`, `Withdrawal`, `WithdrawalText` (EN/DE), `Prune`, `PruneCase`, `WithdrawalCase`; `Upgrade` text: withdrawn records never win and a binary of a withdrawn record is staged over; `UpgradeCase.records[].withdrawn`; `Fixture` requires `prune` and `withdrawal`. `Record` (native.json) is unchanged, so every deployed daemon still reads new records.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🔄️native/🦀️.rs`
  - base (live tree): `cdef4a2261e6ee6f818a9cee23aab642eab824d341d02f3052d5e17180f50771`
  - new: `3f9e80e187b94cfa0af68b0c5aada3947ad161431c7a18944dc4dc73d5d3b01e`
  - re-exports `kept`, `withdraw`, `withdrawal_holds`, `Release`.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🔄️native/📤️publication/🦀️.rs`
  - base (live tree): `66bac5a0fdc815fc404bed4097c8cca78fcb997ed3bc4fe2e0f318acae574cae`
  - new: `e10d95f207edf6fa8cd92999e32a2ac01561086c883376de084e1d2bc21047b5`
  - `Record` gains `release: Option<Release>` (read from `release.json`, validated by `RecordRelease`) and `withdrawn: Option<String>`; `withdrawal_holds`, `withdraw` (bilingual errors), `kept` (keep-N plus the newest promoted record that is not withdrawn); `records` marks withdrawn and never promoted; `promote` refuses withdrawn; `promote_running` skips withdrawn; `upgrade` ignores withdrawn and stages away from a withdrawn installed binary; `publish` prunes through `kept`.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🔄️native/📤️publication/🧪️tests/🦀️.rs`
  - base (live tree): `ca7dd668473d749204a2d2dfbac3064fcd44b9502b17224b9f6f93b22c966fa4`
  - new: `7852e220ec4903cc62e7eb950c30619923862f42b333e4fa694c8d88fe541fa4`
  - Record literals updated; 4 new tests (prune/withdrawal vectors, burst never prunes promoted, withdraw flow end to end, release.json shape).
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🔄️native/🧪️tests/🧫️fixtures/🔣️.json`
  - base (live tree): `4c86177dbef859c8f8d9f44991409eddae04e6ba98404b315ea8281023904db5`
  - new: `6d598b8d08a80f277e649fcd39abf8f9153cea94f9bace80f2205b4801214a07`
  - `withdrawn` on every upgrade record, 5 new upgrade rows, `prune` (5 rows), `withdrawal` (8 rows).
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🔄️native/🧪️tests/🐍️.py`
  - base (live tree): `a3a76835073ba1201b814ab1f0c76f8d8664c9c20ce086d9b96e7ded258cf6da`
  - new: `8a25b8a932a4512f0998316deca985c147fd5ec70de23e89f1801ee1d2232733`
  - oracle extended: withdrawn in upgrade, prune, withdrawal markers.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs`
  - base (live tree): `134fe826f0e596dac886b8bcee1172f9da1aaa806cf93d4525d786ed73f01be4`
  - new: `eabfd0a656a1435ed3a27c04c3e62838cf5a618c6231016a09efc67965d5d5b3`
  - bootVersionV1 56→57; `targetV1` exported; `nativePublicationV1.release`/`.withdrawal`; `nativeWithdrawalTextV1`; `nativeWithdrawalHoldsV1`, `nativeKeptV1`, `withdrawNativeV1`; records carry `release` (from release.json) and `withdrawn`; promoted only if not withdrawn; upgrade rule twin; `promoteNativeV1` refuses withdrawn, `promoteVerifiedNativeV1` skips it; `publishNativeV1({release:{receipt,inputs,dispatcher?}})` copies the members and writes release.json in the same rename, prunes through `nativeKeptV1`; new CLI verb `withdraw --sha256 --reason [--by] [--target] (--store|--worktree)`. The clone file is now the coordinator's 3-way merge with the sibling's mesh-shell (`meshVerbsClosedV1`), one `bootVersionV1 = 57`; the new sha is of that merged file.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.d.mts`
  - base (live tree): `418422f9701dcb9f24409c4eb985c735b7eab1c8897a59c57173f9311fb7a947`
  - new: `2d791ec0b2f2cfd0f68a6e17bd55c0c4871e9977e16ddc452792ec7240f9c7c4`
  - declarations of the above.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🧪️tests/🚮️withdrawal.ts`
  - base (live tree): `new`
  - new: `2662df921ee59db8d6e864736ab2a8848146d3bf7e8ddb5507458d7f7c95c4d1`
  - 
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🟦️.ts`
  - base (live tree): `7bb913385e7056e659db15fec8f260575411fbd4088f486e750f3647aee1348a`
  - clone before my edit: `b8747413d32fafcef6385d0563732f1e297b6c035e8b3092d65bda2d7b35acbf`
  - new: `8f6a4bafc9b482262acd393a317bb915b08ee282247c6ebe6b1c63fb987ce086`
  - `publishNativeAfterInstallV1(..., released)` publishes the record with its release members; new `nativeReleaseMembersV1` (receipt beside the generation verified by `verifyNativeReleaseReceiptV1`, dispatcher it names, native inputs recorded for exactly this binary whose source equals the receipt's). NOTE: the clone file already held the sibling's `nativeLocalStageV1` change before mine (column clone-before ≠ live). Follow-up: `nativeReleaseServerV1(machine)` = `<group>-server`, used by `nativeReleaseOriginV1` and by adoption as the only trusted publisher.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🛬️adoption/🟦️.ts`
  - base (live tree): `new`
  - new: `11f2e03438e626df3c127701e11efa64baf5d9bd33ec343db837447639a45e79`
  -  Follow-up: candidate field `trusted` (record `publisher` === the worker's group server, required option `server`); a record of any other publisher is refused (`untrustedPublisher`) before any of its files is read; reasons `noStore` and `untrustedPublisher`; every reason said once in EN and DE (`Protocol.reasons`).
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🛬️adoption/🧬️schema/🔣️.json`
  - base (live tree): `new`
  - new: `6dcc45dcd5ba54b08e98e706c35863d98dfa435a5290da69a13b38cee10e80aa`
  -  Follow-up: `Reason` + `noStore`, `untrustedPublisher`; `Protocol.reasons` (EN/DE per reason); `Candidate.trusted`; texts name the group server.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🛬️adoption/🧪️tests/🟦️.ts`
  - base (live tree): `new`
  - new: `0ee47540e536087748b759fc0fc2450608809707e844b1a588fa1337dbde6213`
  -  Follow-up: worker-published and other-group records never adopted; reason texts cover every `Reason`; a worker that cannot adopt says the reason exactly once in both languages (no store; store with only a worker's record).
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🛬️adoption/🧪️tests/🔣️.json`
  - base (live tree): `new`
  - new: `61cc0c668a8d9656191bd9795090859d3197cdc4baef31c7968bf4a493498046`
  -  Follow-up: `trusted` on every row, 2 new rows (16).
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🛬️adoption/🧪️tests/🐍️oracle.py`
  - base (live tree): `new`
  - new: `1dee4ec5916c855884178341d28b1b95730c4969a3984ebd9345595356dad637`
  -  Follow-up: `untrustedPublisher` first.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🟦️.ts`
  - base (live tree): `1ce56ef4e338c593c6da6bee9ecd4770c4f6b5ca81157854762a9bd288d46285`
  - new: `3fd83bb0e6f9e1a02b7e93bbc097d1fe0f8f134f6d53af1d47cd43828e927a1d`
  - `buildFrozenRepoReleaseV1`: a fleet worker first runs `adoptPromotedNativeForWorkerV1` (publishes through `stageVerifiedArtifactsV1` with the release owner) and only builds when nothing matches; compiler path collects inputs from the Cargo provenance (unit dep-info + build-script outputs) and the native fallback from the `<name>.d` files Cargo writes beside the executables; both record native inputs after `stageFrozenRepoReleaseV1` (`recordReleaseInputsV1`, never fails the release). Artifact list of the shared release bundle unchanged (green payload keys untouched).
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧾️native-inputs/🟦️.ts`
  - base (live tree): `new`
  - new: `64e0ca983ab8bd15aa502097968ffda68f2e38311532baa7665b7ebed73193a1`
  - 
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧾️native-inputs/🧬️schema/🔣️.json`
  - base (live tree): `new`
  - new: `11f7a71aff0512a6e13578c0c88a22dde54f8fee172bdcfa3b41ef671f29ce00`
  - 
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧾️native-inputs/🧪️tests/🟦️.ts`
  - base (live tree): `new`
  - new: `5bcf7d3915f5d0f98a1acb4f032afca3c2eab653fc7ab4637e4b2bcf4792125d`
  - 
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧾️native-inputs/🧪️tests/🧰️ready-stub.ts`
  - base (live tree): `new`
  - new: `eec6c0c83df90e501d7621c42c70d743b7ee1d5714e9d0e6da09df9f35580bfe`
  - 
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧾️native-inputs/🧪️tests/🔣️.json`
  - base (live tree): `new`
  - new: `5876e6c6e308b00cb5d2d60e429add899ca575c6f31010899de487ad31ff64b9`
  - 
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧾️native-inputs/🧪️tests/🐍️oracle.py`
  - base (live tree): `new`
  - new: `a68de6d1e5807787363b05a449b69d87d3fec588e796b15f9f441eb38ee0d95f`
  - 
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🔄️native/README.md`
  - base (live tree): `new`
  - new: `f39dd78c3a59a24934d4d0172f077ae3eb0ede4a3399a812ae8e1820ca11689e`
  - new: the native module's README with the trust rule for adoptable native bytes (EN/DE): only `<group>-server` publishes adoptable bytes; what a worker checks before running them (promoted with proof, not withdrawn, published by its own group server, release members and server receipt verify, same tree, own re-signature and receipt); compile and say the reason once otherwise; withdrawal and pruning.

Unchanged but read: `🔨️build/📦️release/🔏️signed/🟦️.ts` (reused as is), `📥️installation/✅️verification/🟨️.mjs` (reused as is), `🔨️build/📦️release/🛟️native-fallback/🟦️.ts` (its `directory` result is now used).

## Test results (clone)

- **Rust:** `cargo test -p semio-framework-replica-native --lib` passes 28/28, including 4 new tests. The env was RUSTC=rustc, no wrapper, with the target dir as given.
- **TS (bun), new and directly affected:**
  - `🥾️entry/🧪️tests/🚮️withdrawal.ts` passes 5/5.
  - `🥾️entry/🧪️tests/🧬️native.ts` passes 19/19.
  - `🛬️adoption/🧪️tests/🟦️.ts` passes 7/7 (after the follow-up).
  - `🧾️native-inputs/🧪️tests/🟦️.ts` passes 3/3.
  - `📥️installation/🧪️tests/publish-native.test.ts`, `🏛️release-origin.test.ts`, `🚚️local-stage.test.ts` (sibling) and `native-daemon.test.ts`, together with `🛟️native-fallback/🧪️tests/🟦️.test.ts` and `🔏️signed/🧪️tests/cache.test.ts`: all green. The last combined run was 35/35.
  - The whole `🥾️entry/🧪️tests` set: 90 pass. The only 3 failures are in `🔬️real-module.ts`, and they fail identically on an APFS copy of the clone with my files reverted, so they are pre-existing or from a sibling.
- **Oracles (Python stdlib):** native, adoption and native-inputs all agree. **Ajv** (third-party) validates the native and native-inputs fixtures against their schemas. It also agrees with the withdrawal-marker vectors and the `RecordRelease` shape.
- **Strict parse:** `node --experimental-vm-modules` with `stripTypeScriptTypes` in transform mode and `vm.SourceTextModule` passes for all 9 changed or new TS/MJS files (`items16/strict.mjs`).
- **tsc:** a narrowed tsc run with a 14 GB heap shows no type error in any changed or new file. The remaining errors are pre-existing environment noise, such as missing bun types.
- **Pre-existing failures, not caused by these changes:**
  - `🔨️build/📦️release/🧪️tests/🟦️.ts`:
    - "freezes one actual source cut" and "held release dispatcher refuses an owner edit" fail with `Physical Source revision ancestry required: /var`, because the tmp dir is under the `/var` symlink.
    - "release compiler selects both declared binary targets" fails on a source-text assertion; the expected string is absent in the live tree too.
    - "configured public release…" fails in `invocationPlanRequestV1`.
    - "settles exactly the compiler workspace lock" fails because `cargo locate-project` fails in tmp.
  - `🔨️build/🟢️green/🧪️tests/🟦️.ts`: 11 failures with `Physical artifact capture parent required`. The same set fails on the reverted copy.
  - `signed-release.test.ts` expects a schema `identifier` key that is now `identifiers`.
  - `📥️installation/🧪️tests/🟦️.ts`:
    - A wrong relative import path in the test itself.
    - A missing root `📋️project.json`.
    - A 299 s service timeout. This one caused the long hang of the combined run.
  - None of these files were changed here.
- **Not run:** the dependent daemon crate (`semio-framework-replica-daemon`), to save disk. Its use of the native crate is unchanged API: the `Record` gained fields, and nothing outside the crate constructs it.

## Follow-up: the coordinator's narrow scope for g1-m16-442 (approved)

1. **Trusted publisher.**
   - A worker adopts server-built bytes only when all of these hold: the record's `publisher` is `nativeReleaseServerV1(machine)` (= `<group>-server`, the same origin `nativeReleaseOriginV1` releases from); the record is promoted with a holding proof; it is not withdrawn; and the server's receipt verifies.
   - A record published by a worker, or by the server of another group, is refused as `untrustedPublisher`. That happens before any of its files is read, whatever its receipt says.
   - Tests: 2 new shared rows, Python oracle, and an end-to-end test where the publish step throws if ever reached.
2. **Own signature only.** The worker re-signs and writes its own receipt, exactly as before. The server's signature is never accepted for running; a failed own signature or proof gives `signing`, and the worker builds. Existing tests are kept.
3. **Compile and report once.** If any check fails, the worker compiles and says the reason once, in EN and DE. The new `Protocol.reasons` texts cover every `Reason`, including the new `noStore` (a worker without a fleet store is no longer silent). Tested: exactly one line, both languages.
4. **Trust rule documented.** The trust rule is in the new `🔄️native/README.md` (EN/DE). The module had none.
5. **Merged boot program.** `🥾️entry/🟨️.mjs` was edited only on top of the merged file; the boot version was not bumped again. Since the follow-up, the merged file was not edited.

Follow-up test results:
- Rust native crate: 28/28.
- `🚮️withdrawal.ts` + `🧬️native.ts` + `🚪️gate.ts` + adoption (7) + publish-native, release-origin, local-stage, native-daemon + native-inputs + native-fallback + signed-cache: **72/72 pass** (11 files).
- Strict parse: 9/9 OK.
- All three Python oracles agree, and Ajv agrees.

## g1-m16-442 ("Verified native release receipt required"): findings

- **What the blocker log shows.** Fault 3acdec74 on g1-m16 is thrown by `observeReleasePairV1` (`📥️installation/✅️verification/📦️release/🟦️.ts`). Its cause chain is `Verified native repo installation required: file changed while reading …/.🧬semio/🦑️repo/⚡️cache/🗃️bin/release/repo/repo`. In other words, the release output binary changed while the install door was hashing it.
  - Before it, the log shows a deferred promotion and a rejected green generation, so the worker was rewriting its own output while installing.
  - g1-server's confirmation, and the round-11 table (R1 and R2), tie this to the signing requirement. g1-m02 has `Native release does not satisfy the machine signing requirement` from `🚪️dispatch/🦀️.rs:254`, and six server generations were rejected with `payload does not satisfy the machine signing requirement`.
- **Why a worker cannot verify the server's build.**
  - Every release on macOS is signed with a *per-machine* self-signed identity (`🔏️identity`). Consent is bound to it, which is the point of the identity.
  - Every check on the worker side is correctly pinned to the worker's *own* certificate:
    - green adoption's `verifyArtifact` = `releaseArtifactSigningV1().verify`, the own pin
    - the dispatcher's `SEMIO_INSTALL_SIGNING_REQUIREMENT`
  - A server-built binary is signed by the server's certificate, so it can never pass on a worker. Also, the only receipt that existed binds exactly the server-signed bytes, so a worker cannot re-sign and still hold a verified receipt.
  - The worker therefore always falls back to compiling. Compiling rewrites the release output, and that is the "file changed while reading" race in 3acdec74.
- **What the server's release now carries.**
  - The fleet record holds the server's verified release receipt (`release-source.json`, which binds the server-signed frontend and dispatcher bytes), the dispatcher, and the native inputs, all named in `release.json`.
  - The worker verifies the server bytes with the unchanged `verifyNativeReleaseReceiptV1`. It then re-signs them with its own identity through the unchanged `signedReleaseBinaryV1`, which refuses unless the copy has exactly the receipt's bytes.
  - It proves the result with the unchanged own-pin `verify`, writes the receipt of the bytes it signed, and publishes through the release owner.
  - The install door then finds a verified receipt for a binary signed with its own identity. No check is loosened, and a foreign signature is never accepted.
  - Signing failures, unenrolled machines and failed proofs all end as `build` with reason `signing`. These cases are covered by tests.
- **Open:**
  - **Green-generation path not changed.** Green adoption (`🟢️green/🟦️.ts`, not in my area) still rejects server payloads for signing. The same re-sign step could be applied there, but that was not changed.
  - **Old daemons.** Records stay readable by every deployed daemon. However, old daemons ignore `withdrawn.json`, so they could still take a withdrawn but promoted record until they run boot version 57 or the new native.
  - **Real build not exercised here.** The partition-path collection of build-script outputs reads `<out_dir>/../output` inside the capture. The real compiler path was not run in this scratch clone (disk). If that read is refused under custody, the release is still published, without native inputs, so no adoption happens, and it says so in EN/DE.

## Scratch inputs kept

`items16/strict.mjs` (strict parse) and `items16/ajv-check.mjs` (third-party schema check).
