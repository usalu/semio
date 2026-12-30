# Release descriptor check

Run 20261229T121723812Z-2779-6f621j reported 67 of 76 published descriptors stale against pin 28. Live descriptors at inspection have 61 at channel 25, two at 26, and four at 27. All 67 paths had identical channel values in the held snapshot /Users/ueli/.l/3f08/s/repo and live workspace. The checker reads its repo root through registryCatalogInputView and compares each published descriptor against the pinned value; no evidence of live/held path confusion was found.

Capacity history recorded cancellation of components describe gis --profile release --facet browser --snapshot-sources under swap pressure; GIS was unrelated to these listed failures. The release build remains active and regeneration of all affected components would duplicate heavy work, so it was not started concurrently. The producer supports `components describe --all`; each component links a WASI artifact and atomically publishes its JSON and packed descriptor together. Descriptors are producer outputs and should be regenerated through their owning describe commands, preserving checker authority.

- ✏️s/🔌️plugins/🌊️flow/🧩️extensions/🏗️bim/🧩️component/🔣️.json (channel 25)
- ✏️s/🔌️plugins/🌊️flow/🧩️extensions/📃️list/🧩️component/🔣️.json (channel 25)
- ✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧩️component/🔣️.json (channel 25)
- ✏️s/🔌️plugins/🌊️flow/🧩️extensions/📖️dictionary/🧩️component/🔣️.json (channel 25)
- ✏️s/🔌️plugins/🌊️flow/🧩️extensions/📝️text/🧩️component/🔣️.json (channel 25)
- ✏️s/🔌️plugins/🌊️flow/🧩️extensions/🔤️primitive/🧩️component/🔣️.json (channel 25)
- ✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/🧩️component/🔣️.json (channel 25)
- ✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧠️logic/🧩️component/🔣️.json (channel 25)
- ✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧮️math/🧩️component/🔣️.json (channel 25)
- ✏️s/🔌️plugins/🏭️process/🧩️extensions/🔩️metal/🧩️component/🔣️.json (channel 25)
- ✏️s/🔌️plugins/🏭️process/🧩️extensions/🤖️robotic/🧩️component/🔣️.json (channel 25)
- ✏️s/🔌️plugins/🏭️process/🧩️extensions/🧱️concrete/🧩️component/🔣️.json (channel 25)
- ✏️s/🔌️plugins/🏭️process/🧩️extensions/🪵️wood/🧩️component/🔣️.json (channel 25)
- ✏️s/🔌️plugins/📐️cad/🧩️extensions/🏛️aec-building-structure/🧩️component/🔣️.json (channel 25)
- ✏️s/🔌️plugins/📐️cad/🧩️extensions/🏢️aec-building/🧩️component/🔣️.json (channel 25)
- ✏️s/🔌️plugins/📐️cad/🧩️extensions/📐️spatial-shape/🧩️component/🔣️.json (channel 25)
- ✏️s/🔌️plugins/📐️cad/🧩️extensions/🔥️aec-building-energy/🧩️component/🔣️.json (channel 25)
- ✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural/🧩️component/🔣️.json (channel 25)
- ✏️s/🔌️plugins/📜️imperative/🧩️extensions/🎮️control/🧩️component/🔣️.json (channel 25)
- ✏️s/🔌️plugins/📜️imperative/🧩️extensions/📝️text/🧩️component/🔣️.json (channel 25)
- ✏️s/🔌️plugins/📜️imperative/🧩️extensions/📣️effect/🧩️component/🔣️.json (channel 25)
- ✏️s/🔌️plugins/📜️imperative/🧩️extensions/🧠️logic/🧩️component/🔣️.json (channel 25)
- ✏️s/🔌️plugins/📜️imperative/🧩️extensions/🧮️math/🧩️component/🔣️.json (channel 25)
- ✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🧱️slabs/🧩️component/🔣️.json (channel 25)
- ✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🪟️windows/🧩️component/🔣️.json (channel 25)
- ✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🪵️beams/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/✒️writer/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/➗️mathematical/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/🀄️wfc/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/🌀️procedural/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/🌊️flow/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/🌿️vcs/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/🎞️animate/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/🎪️demonstrator/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/🎬️sequence/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/🏗️fem/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/🏙️bim/🧩️component/🔣️.json (channel 27)
- 🌎️hub/🧩️compositions/🏛️architect/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/🏭️process/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/💠️lowpoly/🧩️component/🔣️.json (channel 27)
- 🌎️hub/🧩️compositions/💡️reasoning/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/📏️layout/🧩️component/🔣️.json (channel 27)
- 🌎️hub/🧩️compositions/📐️cad/🧩️component/🔣️.json (channel 27)
- 🌎️hub/🧩️compositions/📕️norm/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/📕️norm/🧩️extensions/📒️energy/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/📕️norm/🧩️extensions/📓️eurocode-structural/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/📕️norm/🧩️extensions/📗️eurocode/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/📕️norm/🧩️extensions/📙️eurocode-materials/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/📖️playbook/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/📜️imperative/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/📸️remodel/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/🔋️energy/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/🔱️trinity/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/🕸️dag/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🎵️media/🧩️component/🔣️.json (channel 26)
- 🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🏠️bim/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/💼️office/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔢️binary/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔤️text/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🖼️image/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🛠️cad/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🧿️semio/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/🧩️puzzle/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/🪐️space/🧩️component/🔣️.json (channel 25)
- 🌎️hub/🧩️compositions/🪵️sourcing/🧩️component/🔣️.json (channel 25)
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧪️testing/🧩️component/🔣️.json (channel 26)

At 14:01 UTC a conservative capacity wrapper was queued for regeneration (run 20261229T140132784Z-31036-yb1sdk) and cancelled while waiting (exit 130) because its 8192 MB reservation was not a measured compiler envelope and the queue displayed a 512 MB pre-admission. It did not start generation. Use the standard unwrapped operation once competing release work settles.

The producer was queued as run 20261229T141711444Z-23149-qqfdi3; it passed preflight but was cancelled during graph capacity wait before compilation. The direct official command `repo --language=en components describe --all --profile prototype` entered run 20261229T142032330Z-42466-lx710d; its CLI wraps the same workspace:components target, and it also waits for graph capacity. Both route through ComponentsScript and describeComponentsV1.

The producer graph completed and native transpile built, but its descriptor emitter prerequisite twice failed with Rust E0432 at `🧰️framework/🔨️modules/📡️replication/📦️packages/🦀️rust/🦀️.rs:68`: `semio_framework_replication_causal::RetainedTransitionRowComparison` is not exported or defined under replication. Nx began an automatic full retry. No descriptor pairs had been written as of the failure. This facade may be an in-progress concurrent change; it was not removed or replaced.

The replication worker restored and exported the causal comparison. The automatic retry rebuilt that crate and progressed beyond E0432, then failed with E0106 at `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🔭️derived-replay/🔏️replay-probe/transition-candidate.rs:31`: the candidate stores `RetainedTransitionRowComparison` without its required lifetime. The native build is retrying.

The later native pass failed with E0433/E0425 for `ScopedTransitionRowComparison` in `semio_os_spr::causal`, while reporting an admitted-source-plan change. Current live causal and replication facades both export that type and the store candidate uses it; the producer has started another native pass from the updated source.

The later native pass compiled the repaired store-derived engine and emitter units. The outer Nx attempt then reported four failed tasks after about 51 minutes; input observation reported changes and started snapshot retry attempt 2/4. The retry emitted `Original received Nx pool required; retire the original invocation and its descendants`. The enclosing run continues. No disk refusal was observed at this point, and no descriptor pair had been produced.

Exact emitter outcome: `descriptor-emitter-prerequisite` reported `stage: complete, result: built`; immediately after, Nx task failed `ENOENT: no such file or directory, lstat /Users/ueli/Documents/semio/.cache/b/n`. Input-change retry emitted the Nx pool authority error noted above. This is a missing-path error, not a reported disk refusal.

The original announced a restart using the current implementation (1/6), and its replacement was admitted and is replanning. The coordinator verified the emitted prototype Darwin binary persists at its product locator (16,160,888 bytes; SHA-256 `df5275c1a73e14f5160e49e63f25aac466a5d20d2adbaa0a32449ed1ff3210ec`); freshness and descriptor generation remain to be verified.

The replacement reprovisioned `.cache/b/n`, rebuilt native-transpile successfully, and checked the persisted emitter. It reported three source files changed (first `🧰️framework/🔨️modules/🎠️kernel/📤️return/🔤️json/🎠️kernel/🦀️.rs`) and began rebuilding the emitter rather than reusing it.

The live pin advanced to channel 29 at 14:36 UTC, before the replacement emitter build. The release checker’s own catalogue discovery and stale comparison functions counted 76 published descriptors, 75 stale and one current at 17:01 UTC (`20261229T170153980Z-32677-i3j9a7`). The older 67-path inventory reflects channel 28. Completion requires checking the pairs against the pin active at publication.


The replacement emitter prerequisite reported `result: built`; workspace components:describe began and prepared owners. Its own freshness check then found three further changed sources, first `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🏗️builder/🧭️vector-reference-and-colour-input-builders/🦀️.rs`, and started rebuilding the emitter within the same generator. No descriptor pairs had been published at that point.

The workspace describe task subsequently failed in `withRepositoryCargoPassInputsV1` with `Finite actual declared Cargo pass inputs required` (root run log, read `20261229T181228954Z-88395-i7i1mo`). The shared continuation schema caps inputs at 32; the outer driver always includes a scheduler request and the nested path separately rejects an empty roster, so the failing roster exceeded that bound. The lower Cargo admission layer separately caps selections at 64; resolving this requires preserving the actual input views and leases, not merely suppressing the error. Nx reported a surviving descendant and the root invocation is still capacity-waiting; no duplicate was started.

After this failure the official live checker census remained pin 29, 76 published, 75 stale, one current (`20261229T181329519Z-90655-amyc45`), so no descriptor channel publication is observed. A separate worker owns the Cargo input roster fix.

After the failed task, the input observer reported a change, and the snapshot retry reported `The original cache store was replaced; retry the operation`. The enclosing command then announced `Restarting with the current implementation (2 of 6)` and entered another graph preflight (`20261229T181431912Z-96262-vjhm1y`). This is the original owned command, not a second generator.

The replacement verified its graph plan (17 stale tasks) and then remained queued for the 640-to-3817 MB run reservation. After prolonged waiting the coordinator prioritized only this owned growth request using the standard scheduler; active competing grants were left alone. No replacement task has executed, so whether it consumes the roster correction remains unverified.

Before the roster failure, the first replacement completed assets, actor type generation, framework Rust generation, UI contract/UI/styling generation, DSL schema index, native-transpile, flow graph generation, stdio preparation, web support, and descriptor emitter native build. The emitter prerequisite was built in both its separate target and the workspace body; workspace prepare, nine graph-generation, four composition and 33 synchronization commands also completed (`20261229T195446116Z-42672-tbscdf`). These historical completions do not establish current product freshness or authority.

At 20:05 UTC the same official catalogue discovery and comparator returned pin 29, 76 published, 75 stale and one current (`20261229T200502851Z-88717-i9ldqp`). The original was still the only producing run and had yet to admit the replacement. The direct script refused missing Original, and the exact task-only dry probe reached sealed implementation promotion but no plan before cancellation. [Alternate-route evidence](direct-descriptor-authority.md)

At 20:39 UTC the held replacement was admitted (`20261229T203929394Z-49518-14790i` captured the original output). It grew from 640 MB to 2,399 MB of the requested 3,817 MB with one job. Repository boot recovery and native journal activity followed. The original run ID and PID remained unchanged. The ordinary Nx backing was still absent at the early boot sample (`20261229T203943531Z-51065-0i76ql`); the replacement had yet to reach task execution or publication. The unrelated auxiliary preview test had been cancelled before compiling.

After the prolonged queue, the replacement received 2399 MB of 3817 MB requested and proceeded with one job (`20261229T203929394Z-49518-14790i`). Before any of its 17 planned tasks began, Nx storage planning refused: `.cache/b/r/m/profile-guard.json` was written nine minutes earlier; retry in one minute (reference `5a773d4b`). `repository:command` exited 1 and the original producer `20261229T142032330Z-42466-lx710d` settled with exit 1. Its final older E0432 attribution refers to the initial compiler failure; the immediate replacement refusal is the profile guard. The final observer reported 17,486 of 214,108 snapshot files changed in the live checkout, first Cargo.lock. The replacement did not execute its descriptor task; whether it would consume the roster fix remains unverified.

After the coordinator verified the profile guard had aged beyond its stated hold, the single replacement started as `repo --language=en components describe --all --profile prototype --snapshot-sources`, run `20261229T204100040Z-55470-3forw4`. This uses the ordinary live outer target and the authored inner held-source route.

The held-source replacement `20261229T204100040Z-55470-3forw4` exited 1 during graph discovery before task execution. The resident service refused `Invalid or duplicate playground variant in 🌎️hub/🧩️compositions/📕️norm/🧩️extensions/📒️energy/🧩️component/📦️packages/🦀️rust/Cargo.toml` (reference `196b8fc7`; host log `.cache/f/host-log/host-e9f8b8d8ab70.log`). Its final observer recorded 52 of 216,889 snapshot files changed in the live checkout. No generator task ran.

The graph inference validator uses one global playground-variant map across component manifests. The live energy component declares `din18599`, `din4108`, and `din16798`; the norm root component also declares `din4108` and `din16798` (`20261229T205332255Z-83264-0wq7cu`). These individual names match the validator syntax, but the latter two collide globally. The semantic owner of those declarations needs to be established before changing them.

After the Norm worker removed stale base-component variant declarations according to the authored composition ownership table, the sole held-source replacement started as run `20261229T205441059Z-85589-k34h4h` with the same direct components command and no outer snapshot.

The replacement `20261229T204100040Z-55470-3forw4` completed nearly all graph owner checks, then exited 1 before tasks at reference `196b8fc7`. Four playground variants were declared by both the Norm base component and their canonical extensions. The base now omits those duplicate rows while the extensions retain the authored ownership. The independent Norm check passed all 15 families. The real live `playgroundSessionTargets` call loaded the declared catalog provider and synthesized 160 sessions from a 4,137-manifest search (`20261229T205517841Z-86993-vefbrw`), including all four Norm sessions and Trinity Rewriting. The sole replacement is `20261229T205441059Z-85589-k34h4h` with the same inner held-source flag. Its fresh planning digest starts `sha256:152c6905efc7` and contains 216,909 files. [Ownership repair](NORM-PLAYGROUND-OWNERSHIP.md)

The replacement graph worker exceeded a 5441 MB booking and automatically cut its work smaller (step 3 of 6), reusing validated records. Its graph then answered and verified with 17 stale and zero current tasks; the duplicate playground refusal did not recur. Execution subsequently queued to grow the run reservation from 640 to 3817 MB.

At 21:34 UTC run `20261229T205441059Z-85589-k34h4h` successfully verified all 17 planned descriptor tasks after the Norm repair. All 17 were stale before execution. The graph reader completed 1,601 owner records and recovered from a memory overrun using a smaller memo-backed slice. The execution request `B3Pad08wY6Z4YVj5Dp5HLw` (PID 85633) then waited to grow from 640 MB. The normal scheduler assigned that exact request top priority (`20261229T213419072Z-23501-1fulmr`). Its minimum is 2,304 MB, its preferred execution reservation 3,817 MB at one job, and no competing grant was stopped. No task execution or paired publication was observed yet.

The live release checker was repeated at 22:02 UTC (`20261229T220245036Z-81561-1qnmbr`). Channel 29 remains pinned, with 76 published entries, 75 stale and one current. The sole descriptor run was still queued and had not published a pair. The prior Rust profile marker was absent at the 21:52 UTC read (`20261229T215210430Z-31599-9pjq6b`). No cache marker was manually removed.

The Rust profile marker reappeared with mtime `22:26:30.949 UTC`. A read-only audit worker had tried a CLI help path that briefly entered Cargo and was cancelled around the same time. The writer was not independently identified. No marker was altered, and the sole descriptor request remained queued through the recency window. At the 22:37 sample (`20261229T223707048Z-95108-cjupe5`) the same marker was 636 seconds old. Its earlier recency restriction had elapsed before execution admission.

The execution log's elapsed counter reset after roughly 4,712 seconds of growth waiting. A direct host ledger check at about 22:53 UTC confirmed the same `B3Pad08wY6Z4YVj5Dp5HLw` request, PID 85633, original arrival, top priority and 640 MB grant. The timer reset did not restart graph planning or admit the descriptor body.

At 23:05 UTC the same verified execution request grew from 640 MB to 2,628 MB and proceeded with one job. Repository recovery entered its native journal without the earlier recency refusal. A read at `20261229T230549520Z-81901-937160` found `.cache/b/n` provisioned at 23:05:36 UTC and the old Rust profile marker absent. No descriptor task had finished at that sample.


At 2026-12-30 00:17 UTC the sole held-source generator `20261229T205441059Z-85589-k34h4h` entered its built-in restart after execution failed. It admitted 2628 MB and ran the 17-task Nx plan. Native transpile compiled successfully in 8m59s. The descriptor emitter compiled and captured its Darwin artifact, then completed 1,374 retained provenance claims. Its task failed on `ENOENT: no such file or directory, lstat /Users/ueli/Documents/semio/.cache/b/n`; stdio preparation separately reported `Original received Nx pool required; retire the original invocation and its descendants`. Nx did not run `workspace:components`, so no descriptor publication was established. The root reported `repository:command failed (75)` and `Restarting with the current implementation (1 of 6)`; its replacement remains active. The shared cache was not manually altered.

During the admitted run, Cargo compiled the native transpiler, built the emitter executable and rechecked 1,374 provenance claims. A fleet ordinary image sweep removed the live bare Nx backing at 00:07:05 UTC, so emitter handoff failed on `lstat .cache/b/n` and stdio refused the missing received pool. The generator body never published pairs. The same root command announced automatic replacement 1/6 and stayed active. The underlying collector fix passed eight focused tests and was installed in both local gate copies around 00:20 UTC. [Collector evidence and installed verification](NX-BACKING-RETIREMENT-INVESTIGATION.md)


The sole automatic replacement compiled the emitter (619 Cargo units, 2,528.460 seconds), rechecked 2,575 retained claims, and staged its deliverable and captured the 16,168,616-byte Darwin product. After further provenance it failed in the Nx authorizer with `ENOENT: no such file or directory, lstat /Users/ueli/Documents/semio/.cache/b/o` (read `20261230T042956936Z-41938-80ptrm`). This is the native fixed-image path `o`, distinct from the earlier missing Nx pool `n`. The graph continued with `@semio-tech/stdio-preparation:prepare:prototype`, waiting for exclusive native-fixed-image access. No descriptor publication was reported. The original remains active for its own settlement.

The stalled original was gracefully interrupted once and exited 130; subsequent official all-directory lease status showed no holdings or waiters for its session or observed PIDs. After v41 deployment verification and the coordinator’s authorization, the sole replacement started with `repo --language=en components describe --all --profile prototype --snapshot-sources`, run `20261230T043222095Z-58444-qkfm9y`, PID 58444.

Replacement `20261230T043222095Z-58444-qkfm9y` verified the 17-task graph, then exited 1 in runtime setup before any task: `Internal error: Nx collection inventory exceeds its bounded source budget (reference 0a8cbb2b)`. `OriginalAdmissionClosed` was the consequence of repository:command failure. Rust cache image admission was degraded at 15,502 MiB host free, requiring 8,192 MiB above the floor. The planning snapshot saw 937 of 217,810 files change in live checkout, first Cargo.lock. No descriptor publication was reported.
