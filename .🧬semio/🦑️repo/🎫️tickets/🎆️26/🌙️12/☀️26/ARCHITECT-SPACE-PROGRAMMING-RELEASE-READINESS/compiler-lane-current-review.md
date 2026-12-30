# Current compiler lane review

At 2026-12-29 15:52 UTC the f9da lane `/Users/ueli/.l/3f08/x/p-16c1dec9/m/u/l/pe77b37` exists. Its metadata records snapshot f9da, `holdUntilMs=1798554530767`, expired against observed `1798559491426`; the live lease census contained no holder naming this lane. Its `lane.size` records 13,366,863,647 logical bytes, not a physical-reclaim guarantee.

The repository-owned exact selection route is `repo tools exec --light bun -- <unit-cache/📜️script.ts> --semio-unit-cache plan --root /Users/ueli/.l/3f08/x/p-16c1dec9/m/u --lane pe77b37`. The exact plan returned `eligible` in run `20261229T155217395Z-49557-7iokxw`. The corresponding guarded collector replaces `plan` with `gc`; source `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🎯️selected/🟦️.ts` rechecks identity, restart hold, live process markers, build leases and active compilers before removing. A plan is only advisory. Generic `repo cache gc --area=unit-cache --reclaim=1GiB --dry-run --json` returned `plans: []`; it is not the selected-lane plan. No collection was run.

Current 401a descriptor `20261229T144632856Z-96932-b5ikt1` is running and holds compiler writer for `/Users/ueli/.l/3f08/x/p-16c1dec9/m` and target `u/l/qaea965/t/69a939d29684e747e483dbe65dc6e18a`; its product producer is separately pinned at `.cache/b/p`. Component builds target `wasm32-wasip2`, but the upcoming guest lane/target path is not yet exposed in the inspected run output. Do not infer guest lane reuse or physical reclaim from recorded lane bytes. Managed image expansion requires exclusive custody and is not established safe while current holders exist.

The managed maintenance request `20261229T155259268Z-51043-yphal0` was canceled while queued after more than two minutes. The exact owner collected only the eligible `pe77b37` lane in `20261229T155523232Z-57000-0tycwl`. Post-collection check `20261229T155538816Z-57597-0u1nlz` measured 9,522 MiB free in the compiler image and 17,836 MiB on the APFS workspace volume; the running `qaea965` lane was still present.

## December 29 follow-up at 16:59 UTC

The exact selected-lane planner reported the two old, coordinator-owned native descriptor lanes eligible in `20261229T164829995Z-96680-lmky67` (qca07f5, obsolete 960f cut) and `20261229T164829991Z-96682-ab3bbb` (qaea965, superseded 401a cut). Guarded collection removed only those lanes in `20261229T164849256Z-97291-dq07yu` and `20261229T164921672Z-98599-nnslqq`. The compiler image had 10,311 MiB free and APFS had 15,647 MiB free at 16:50 UTC. The latest failed cc14 predecessor lane qf5c9ad was preserved. The superseded 2f3d source lease then released itself in `20261229T163416918Z-66288-7l3lxm` after the coordinator wrote its owned release marker.

## December 29 at 17:52 UTC

After the cc14 guest actor-host compile failure, the exact planner identified native prerequisite lane q9bc365 as eligible (20261229T175217820Z-70980-7lqcjk). The guarded collector removed only that owned lane (20261229T175224138Z-71229-i99163). Exact guest lane pc71ec6 remained held (20261229T175217810Z-70979-0ehn9o) and was preserved. Its metadata and frozen cut remain available for diagnosis.

At 19:15 UTC (20261229T191524630Z-56489-29upkh) APFS had 11,958 MiB free and the mounted compiler image had 7,976 MiB free. The stale pc71ec6 guest lane accounted for 3,861 MiB of entries, but only 117 MiB of them had one filesystem link. The live q71bc68 emitter lane accounted for 1,553 MiB of entries. These are filesystem block counts, not guaranteed reclaimed physical space. Preserving the predecessor until the new guest comes up avoids discarding potentially reusable output.

At 19:37 UTC APFS had 10,307 MiB free and the mounted compiler image had 7,297 MiB free (20261229T193706871Z-9617-fw8kyg). The current descriptor prerequisite and its held source are active. The 100 MiB disposable old Pages repack was removed after measurement; no product image or protected compiler lane was removed. The current disk-recovery schema specifies no fixed-image retirement or reclaim profiles for this route.


## December 29 at 20:11 UTC

After passing dependency preparation, native descriptor 20261229T200428248Z-62619-t7yw57 reached source snapshot capture. The managed host guard identified script PID 62625 at 804 MB against its 768 MB grant, danger from swap churn, exit 137 (bounded inspection 20261229T200822749Z-69396-8bxm35). The old 752431bf4323 generation retired after its hold released. No replacement was sealed. The abandoned stage remains for managed cleanup. Workspace APFS then showed 15,414 MiB free and the compiler image 7,205 MiB free.

A normal 1,280 MB capacity request is pending in 20261229T200849417Z-70125-yc1ke5. It reserves more memory for the orchestrator and preserves the machine floor and swap checks. The inner managed descriptor will have its own exact receipt after admission. The current proof stays installed.


## December 29 at 20:28 UTC

The second canceled capture left exact stage .t13973-f233a2f8 with 191,208 regular-directory file entries and 1,701 MiB in a later filesystem sample (20261229T202533367Z-51951-gcldn2). The native disk monitor reported hard pressure while the workspace had 13,270 MiB available (20261229T202717679Z-60821-9fcq45).

The repository snapshot stage owner removed only that abandoned directory in 20261229T202810804Z-64666-agbcxo. The ticket guard checked the failed managed run, exact terminating PID, dead owner, existing backing directory, and exact sole eligible stage. Workspace free space then measured 14,801 MiB (20261229T202838198Z-66772-rttqiv). The 1,536 MB release reservation and its Pages handoff remain active. No published files, frozen generations, live work, or other compiler lanes were collected.


## December 29 at 20:36 UTC

Descriptor 20261229T202503066Z-51051-b339w9 sealed source 4f36827c57b655bfef8d02e5075299a6e02888c5a32851b31ba78f721350f893, 209,953 files and 1,990 MiB, and entered the native descriptor-emitter prerequisite (bounded inspection 20261229T203534076Z-96090-lw5hxk). The exact checked source hold is 20261229T203538729Z-96452-a6g5rm. The handoff 20261229T202519393Z-51534-rxye5g is active. The native prerequisite was admitted in lane q7bed7b with 1.8 GiB compiler growth reserved.

The scoped frozen source audit confirms production actor-host 220,060 bytes, reactor-turn 235,796 and completed input 42,657, three of the six measured Rust targets. Frozen retained-command-operation is 263,159 production bytes and 268,736 library-test bytes against 262,144. Frozen actor-host library tests measure 4,048 lines against 4,000. The separate reactor-turn library tests measure 3,394 lines and 255,084 bytes and pass their caps. These are source measurements, without a native compiler diagnosis (20261229T203602997Z-97856-0je8e5). Live retained-command-operation now measures 256,053 production and 261,630 library-test bytes in a subsequent coherent edit (20261229T203639530Z-99658-a18k3y). The standalone Pages proof remains installed.


## December 29 at 20:44 UTC

The exact frozen Cargo source boundary is configured in report mode, as authored by the repository boundary policy. The wrapped Cargo invocation reports the selected unit’s excess in report mode and rejects it only in refuse mode. The ordinary descriptor builds, rather than tests, its selected target. The over-limit frozen retained-command closure still needs the live repair for a fully compliant successor. Static analysis of the frozen qualifier found no definite type error, while also confirming it remains off the mounted publication path. See [the retained-command audit](./checks-durable-commit-journal.md).

The host prerequisite emitted 216 compiler artifacts and the Pages handoff was still waiting (20261229T204406970Z-29829-3tumci). Workspace free space before this sample was 12,237 MiB and the compiler image had 7,114 MiB free (20261229T203808497Z-6031-aj2yli). Selected lane q71bc68 was eligible according to its exact plan, but only 85 MiB of its entries had one link, and collecting that compiler-image lane would not establish a matching APFS space gain. The old guest lane similarly had only 115 MiB of single-link entries. Both were preserved pending real guest reuse or a storage need.


## December 29 at 21:16 UTC

Host Cargo emitted the exact fresh `semio-plugin-describe` executable in q7bed7b for snapshot 4f36827c57b6 (20261229T211340861Z-56273-p5kv4j). The active descriptor reports 620 artifacts and is reading managed Cargo provenance records before beginning the Wasm guest phase (20261229T211555194Z-94904-zucnvc). No guest artifact exists yet. The exact-source hold and Pages handoff remain active.

The selected renderer and font artifact inventory passes the release owner's available-file checks. The retained Graph package exposes the renderFrame boolean required by the live presentation wrapper. The inventory does not establish source provenance or prove a GPU frame in the packed browser. See [the renderer audit](./programming-renderer-artifact-audit.md).


## December 29 at 21:23 UTC

The exact 4f368 host emitter finished and its provenance stage reported built. The subsequent guest source admission refused the frozen `semio-plugin-retained-command-operation` closure before guest compilation (20261229T202503066Z-51051-b339w9). The owner error was 263,159 source bytes in nine files against 262,144. The physical reader reached `retirement-run.rs` with 2,533 bytes of aggregate capacity remaining. The file is 3,548 bytes and its actual digest matches the sealed ledger; the remaining budget was the cause of the nested refusal, without an incorrect file extent or corrupted snapshot. The warning-only Cargo boundary and this enforced guest source-budget gate are separate.

The live owner now measures 256,053 production bytes and 261,630 test bytes. The advisory production scan of all 811 previously selected local guest manifests completed without an over-limit or unavailable unit (20261229T212228075Z-83303-jxyg0x). The new governed release descriptor 20261229T212152495Z-81680-gzv0cg and handoff 20261229T212243485Z-83960-1glrgf are queued. The old handoff exited before Pages preparation, and the exact 4f368 source hold was released for managed cleanup. The installed proof remains 326d694eab36.


## December 29 at 21:36 UTC

The exact failed 4f368 source snapshot was retired through its repository owner after the original descriptor terminated and our independent hold was released. The managed retirement returned removed=true (20261229T213307410Z-14544-ztzic4); a subsequent probe confirmed the directory absent and 13,646 MiB available on the workspace volume (20261229T213622912Z-24459-0r4fqa). The sealed receipt recorded 209,629 files and 2,086,289,324 bytes. The sample before retirement reported 12,022 MiB free, with other active processes also using the host. The Pages proof was outside this retirement scope.

The successor descriptor is still in the 512 MB command bootstrap queue. Its 1,536 MB snapshot request has not begun. The 4f368 host emitter has current individual source hashes and stale authoritative lock closure provenance because live actor-host now depends on the extracted reactor executor. Its warm admission needs a current closure; the old executable was left intact under its existing receipt. See [the emitter reuse audit](./emitter-4f-reuse-audit.md) and [the release ordering audit](./describe-admission-order.md).


## December 29 at 21:53 UTC

The fresh descriptor remained in its 512 MB pre-execution command queue at the 21:52 sample, with 1,802 seconds elapsed and the handoff still waiting (20261229T215219480Z-70526-3v7e6e). A source audit found the existing command runner admits directory fingerprinting before submitting the exact scheduled execution request and did not find a supported way to remove that stage while retaining the governed 1,536 MB grant. This describes the current source path and is consistent with the wait, while the captured log does not independently bind the installed executable to that implementation. A fleet readiness retry still returned its store unavailable. Active competing process parents were present; no unrelated process was stopped.

The production Pages publisher now requires the same staged checkout to run sequentially in Chromium, WebKit and Firefox, followed by Chromium large Checks. Its installed Chromium smoke is pinned separately. Combined fixtures passed 16 tests and 81 assertions, and the final publisher bundled. An intentional absent-directory invocation stopped at the first managed child with exit 1. No fresh packed browser passed yet. See [production browser matrix](./production-browser-matrix.md).

## December 29 at 22:16 UTC

The governed Architect descriptor 20261229T212152495Z-81680-gzv0cg passed its command queues, captured source b9a483ffa696caef5271e33d60c542c0ae56a9782d6bf103b92bdf27a849b97f and advanced into the native emitter build. The sealed receipt has 209,727 files and 2,086,686,372 bytes. The capture reported 121 seconds and three observations. Its independent exact hold is active at 20261229T221437183Z-71942-iqy5h0, PID 72100. The same Pages handoff 20261229T212243485Z-83960-1glrgf continues waiting on the descriptor.

The exact frozen advisory scan reported 812 manifests, with none unavailable or over the production source bounds (20261229T221459793Z-72787-k56sa3, parsed 20261229T221536911Z-74271-hpuzos). The roster is the previous 811 guest manifests plus the newly extracted reactor executor. It measured retained-command-operation at 256,053 bytes across nine files, within the 262,144-byte bound. These are frozen-source measurements before actual guest admission.

The native host builder admitted 548 selected source units, measured 3,268 files and 43,770,967 bytes, and acquired one compiler core. It initialized lane qbdca14 and read zero reusable compiler units at the checkpoint (20261229T221549793Z-74724-lgww7o). The installed Pages proof remains 326d694eab36.
