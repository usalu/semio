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
