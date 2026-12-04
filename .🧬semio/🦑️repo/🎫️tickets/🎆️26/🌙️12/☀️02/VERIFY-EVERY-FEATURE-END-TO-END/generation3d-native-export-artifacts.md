# Generation3D Native Export Artifacts

No `prepared-rich.gltf` was found in the prior `PROCEDURAL-FEATURE-COMPLETE` ticket, including ignored files. Bounded inspection of `J:/t/codex-stage3d/debug` and `J:/t/codex-stage3db/debug` found no top-level executable or `deps` test executable; those lanes retain Cargo build and incremental directories, not a confirmed runnable producer. This does not inventory every external artifact store. The prior October 3 ticket reports a native rich-export pass and a glTF Transform pass on its then-current 6,929-byte main and 6,934-byte edge outputs, but those generated files are no longer present in that ticket; it is historical evidence, not a current-byte oracle.

The smallest existing producer is `artifact_surface::gltf_prepared_export_retains_rich_channels_and_role_sampling` in Generation3D `🚪️io/🧪️tests/🗿️artifact-surface/🦀️.rs:764`, mounted by the `io-round-trip` integration test. After its assertions, it writes `prepared-rich.gltf` and `prepared-rich-edge.gltf` under `SEMIO_TEST_ARTIFACT_DIR` (lines 937–941). The direct owning selection is `repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-procedural-generation3d --test io-round-trip gltf_prepared_export_retains_rich_channels_and_role_sampling`, from its Cargo workspace, with the artifact directory issued under the ticket. Its package router also declares an `io-round-trip` artifact-surface selection through `runArtifactRustTests`; inspect current target and resource admission before running. The broad ticket records the current frozen Cargo authorizer failure, so this command is a route, not a demonstrated executable success.

Point the repaired Bun oracle at that same artifact directory only after the native test succeeds and creates the file. The native law writes only at the end, and an absent file now skips the oracle. No build or execution was started in this audit.

## Current managed export attempt

The verification wrapper starts the locked offline Cargo law through ordinary repository ingress in the Generation3D workspace with two requested cores. It uses a newly made ticket output directory so older files cannot satisfy acceptance. After Cargo reports the named law as passed, the wrapper requires both files, checks their glTF 2.0 metadata, records both digests, and runs the existing independent glTF Transform oracle on the primary result. The invocation captured 177,291 files in two rounds under snapshot digest sha256:6c07effe8c9a and advanced to loading the pinned Cargo ingress. No native export or oracle result has been observed.


## Live native glTF acceptance audit

The active verifier launched 
epo cargo --store=shared --configuration=prototype --parallelism=2 -- test --locked --offline -p semio-s-artifact-procedural-generation3d --test io-round-trip gltf_prepared_export_retains_rich_channels_and_role_sampling. The physical chain at the read-only sample was repo PID 28260, Bun 68152, captured repo-2 Bun 14720, immutable loader 57020, and native orchestration preparation PID 44396, running synchronize for the selected generation3d manifest and package. No Cargo, rustc or test child appeared in that tree. Its five-second sample advanced kernel time 4,342,500,000 to 4,476,093,750 units, user time 1,937,031,250 to 1,964,687,500 units, and other I/O operations 23,753,341 to 24,362,181, while read operations remained 60,107. This is active preparation, not a native test result. The latest sampled 
ative.log tail reported source.inventory.imports; it contained no terminal result.

The ticket runner erify-generation3d-native-gltf.mjs requires the native test to pass, both prepared-rich.gltf and prepared-rich-edge.gltf to exist, and the independent oracle test to pass without skip. At observation time the ticket output directory contained only 
ative.log: the two generated input files have not yet been produced. The installed @gltf-transform/core package and the authored oracle and fixture exist. The oracle uses NodeIO to read both files and checks channels, identity, materials, texture sampling and edge attributes. No owner, test source or browser process was changed by this audit.

## Current-source native export retry

The previous verifier and its Cargo law had no live process in an exact command-line inventory. Its output directory still held no glTF files. The verifier now uses a fresh ticket-owned directory on every run. The ordinary locked offline two-slot Cargo ingress has started source capture in session 50638, writing to gen3d-gltf-sLqTO9. Acceptance still requires the actual native law, both emitted glTF files, their hashes, and an independent glTF Transform check without a skip.

## Isolated Direct Native Retry

Session 50638 terminated with scheduler runner loss before Cargo. The old J: Generation3D lanes lack runnable test binaries and J: had 4.4 GB free; E: had 133 GB free. A new verifier, `verify-generation3d-native-direct.mjs`, uses a fresh `gen3d-direct-` artifact directory, a previously absent isolated `E:/t/gen3d-native-direct` target and build directory, the pinned nightly compiler and existing offline registry. Its registered light Cargo invocation uses the exact native law, locked offline resolution and one job. After a successful law it requires the two newly emitted glTF files, hashes them, and requires the independent glTF Transform oracle to pass without skip. No generated export is substituted.

Capacity-gated session 65330 admitted a 3072 MB outer grant and created `gen3d-direct-a0jSgD`. It exited 1 because Cargo refused to update the nested Generation3D `Cargo.lock` under `--locked`; no compilation, native export, or oracle verdict occurred. The root Cargo workspace explicitly excludes `✏️s` and this nested workspace, so its root lock and currently running tests cannot establish the same package and test. `repo limits` reported no warning for this nested manifest, despite Cargo's locked failure.

A detached resolution attempt in `inspect-generation3d-lock.mjs` copied only the lockfile into a generated directory and requested an alternate lockfile path, but the pinned Cargo 1.99.0-nightly rejected `--lockfile-path` for `metadata` before resolving. No live lock was modified and the dependency delta remains unknown. Resolving that delta requires a safe detached workspace or a supported repository lock workflow. This direct route does not establish that the managed snapshot route is repaired.

The managed session 50638 exited 1 with scheduler runner loss 4332cbf2 after admission, before it produced either requested glTF. The first independent direct native retry reached Cargo and stopped because the exact nested workspace lock is stale. The root workspace excludes this package. The isolated retry route remains available once the nested lock is reconciled and validated offline.

## Nested Lock Reconciliation

Read-only process inventory showed no other matching lock generator. The advisory claim service did not respond, so no claim was confirmed. The first offline metadata attempt failed on the configured rustc wrapper before changing the lock; rerunning with the same explicit wrapper override as the native verifier succeeded. The nested manifest retained SHA-256 `3edc1aec42dfef85ce10eecd280355a6f0963a412627849c0d742530d02300ba`. The lock changed from `33d5e63c199717e7a45c9507a15a6eeabd43da275f16a6684a6f6880122ad4e1` to `bacedc295e76475816f33cc27248f70361232feb3e7625dfd78325756c603723`, with 1,500 to 1,502 packages. Cargo added local `semio-framework-rust-syntax` and `semio-s-artifact-stdio-binary-editor`; it updated dependencies of compiler, mesh-model, stdio binary, binary io-registry, binary mutations and stdio txt. No third-party package identity changed. A subsequent full `cargo metadata --locked --offline` succeeded and retained the resulting lock digest. `reconcile-generation3d-lock.mjs` captures and compares the identities and edges in memory.

The isolated exact native verifier restarted as session 75461 after the lock validation. Its verdict remains pending; it still requires both newly emitted files and the independent oracle.

The nested Generation3D lock was reconciled offline. The authoritative locked full metadata recheck passed and the package changes were local workspace identities and dependency edges. One isolated native verifier is compiling through the pinned toolchain in session 75461, against a fresh output directory. Both physical exports and the independent oracle are still required.

## Native Handle Revalidation

Session 75461 is no longer registered, and the process inventory found no matching verifier or Cargo invocation. Its `gen3d-direct-GqF8wN` output contains only `native.log`, last modified 15:34:11 UTC, ending with compiler warnings without a terminal result. The cause of disappearance is unknown; no native export verdict can be inferred. The isolated E: target and build directories remain available, with approximately 127 GB free on E:. A briefly started replacement, session 3618, was cancelled before it produced output; subsequent process inventory found no matching verifier. The parent will own any recovered verifier handle to monitor it through completion.

The previous isolated command disappeared without a terminal line or output pair. Before reuse, a Win32 process inventory found neither the verifier nor a command referencing its target. The coordinator restarted the same locked native verifier with the existing isolated E: target and a new ticket directory in session 49069. The resumed process is emitting real Rust compiler output. Its own exact glTF production and oracle checks remain mandatory.
