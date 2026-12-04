# V11 graph and component source comparison

Process V11 produced a source-bound locked WASI graph and receipt. Its graph contains 1,043 units. After replacing the absolute held source directory with a common marker, its graph exactly matches V10's, including the dependency and compiler unit structure.

The sealed workspace file contents differ at 351 paths. I compared the V10 linked Cargo dependency output against both sealed manifests by file digest, ignoring inode and mtime differences. Of 7,910 local Process input paths, five have different sealed contents. These are the Viewer workpiece source, the Hub lockfile, and three shared Rust files. The same three Rust changes are present in each of the 4,310-path Robotic, Wood, Concrete, and Metal input sets. They are Actor retained-turn return handling, Job context, and plugin command ingress. That overlap rules out treating the roots as source-identical under the existing proof, even though the Process unit graph structure is identical. The V11 build still uses its own graph receipts and isolated final paths.

V11's first 1 GB graph request waited 369 seconds. After promotion through the existing scheduler it admitted and completed, then Robotic entered the queue with its own 1 GB request. A later host sample showed all visible waiters blocked by memory, with raised pressure and the Warden guard active. The scheduler already permits bounded backfill under defined room and aging constraints. Its stricter head-of-line reservation helps large jobs acquire capacity once running jobs drain. For this acceptance path, batching brief serial graph operations under one verified normal reservation removes repeated admission waits without changing the general fairness policy.

The two source holders and all three V11 companion checks remained live. V11 has not yet linked or published its components, and the canonical dev request remains pending.

The repository already tests bounded backfill, strict priority, starvation, and release of an unachievable head. I reran those four suites against the current worktree. All 25 tests passed with 89 assertions, including the independent Python comparisons. This supports preserving the general scheduling policy while reducing the number of short, serial capacity acquisitions in the Process pipeline.


All five V11 locked graphs now pass. I independently checked the raw graph hashes against their receipts, the workspace path and source digest, the locked WASI profile and component root, and graph reachability from that root. Process has 1,043 reachable units. Robotic, Wood, Concrete and Metal each have 829. Every graph is bound to the same V11 held source.

The live publisher entered the Process build step. Its 4,096 MB reservation was still pending at the latest check. The gate reported both real memory pressure and the current session share, so entering this step does not establish that Cargo compilation began.

The Process build request aged out of the session-share limit, and the live admission decision changed to memory. I promoted the exact V11 build request through the scheduler after confirming its owner. This changes ordering without replacing the process or its memory requirement.

The other large Process reservation belongs to the native `descriptor_is_fresh` test. Its `semio_hub_process_component` rustc child has reached the native linker. The process tree was suspended under Warden pressure at inspection, and the linker had accumulated 35 seconds of CPU. The tree and its grant remained live. V11's source holder is also still live. The latest check has no completed native descriptor verdict or Process WASI compile receipt.

The next process sample showed the native descriptor linker resumed and using CPU. The V11 WASI reservation was still pending under memory pressure. The five-component proof, publication cancellation, source custody, mounted Viewer receipt, and cold candidate custody tests all passed on rerun.


V11 received its 4,096 MB reservation with 7,523 MB reported available and began compiling from the held source. The first active sample showed 83 distinct package start notices and a live Cargo/rustc process. Those notices do not count finished units or measure the remainder of the link. No WASI artifact has been published yet.

The separate native descriptor cargo command ran `descriptor_is_fresh` successfully on source `a782b83a18f3`. Its Cargo telemetry reported 1,057 units, with 496 compiled locally and 489 offloaded to other machines. The extraction wrapper marked the result invalid because a scheduler progress message interrupted the named libtest line. The unchanged retained log contains the passing result and a source-bound receipt. A read-only recovery of this evidence is underway.

A fresh capacity-status process briefly failed while the Warden process helper was being extracted in the shared worktree. The loop imported `../📖️process/🟦️.ts` before that path appeared. I compared the missing exports with the known implementations on the held V11 source. The concurrent update supplied the helper and added it to the Warden code-digest inputs. I left that work intact.

The normal `repo capacity status --json` command now succeeds. The existing Warden source test passed and independently verifies its digest against the content list. I verified the V11 source and build grants were still live under their original processes. No restart or capacity bypass was used.

The live Cargo run advanced from 292 to 317 package-start notices across two samples. A rustc child was running at about one CPU core. No compiler error or final artifact receipt appeared. The signed V11 Linux and Windows watchers still report that they are waiting for workspace-ready workers.


The next active sample recorded 460 distinct Process package-start notices with no compiler errors. All 460 names also occurred in V10's 810 package-start notices, and 459 appear in the first 460 V10 notices. The order differs, and package starts do not count Cargo units or prove why a particular unit was rebuilt. This is direct evidence of extensive repeated compilation between these two held sources. A controlled comparison with per-unit Cargo fingerprint traces and the exact held artifact and dependency proofs can identify which reuse is sound.

The live Cargo run advanced to 479 package-start notices with no compiler errors observed. Cargo and its rustc child remain active. The old cold, Viewer, and Chromium controllers are live and have not written their publication-release receipts. The canonical dev request remains pending.

V11 reached 498 package-start notices with no compiler errors observed. At that sample rustc was actively compiling the binary I/O registry. V10's 94m44s aggregate was corroborated by the source-stamped start marker and final WASM timestamp, but no timestamped per-unit or link-start evidence survives. Those artifacts do not support an estimate of V11's remaining compilation or link time. No publication or native platform terminal receipt appeared.

During a two-and-a-half-minute observation, the V11 run advanced from 542 to 554 package-start notices. The last rustc child continued accumulating CPU time at about one core, and there was no compiler error, link result, companion terminal, or dev child. A fresh check also matched all five renderer input hashes against the V11 manifest.

### Package-start comparison near the end of the historical compile

The completed V10 Process raw log contains 810 distinct package-and-version compilation starts and one terminal `Finished` line at 94 minutes 44 seconds. The current V11 sample contains 779 distinct starts, all also present in V10, leaving 31 historical starts unmatched in this sample. Starting a package is a log event, while Cargo's locked graph counts compiler units. The final Process component crate had yet to start in this V11 sample. These counts establish which starts have been observed. They provide no timing bound for the remaining compilation, linking, four other components, or publication.
