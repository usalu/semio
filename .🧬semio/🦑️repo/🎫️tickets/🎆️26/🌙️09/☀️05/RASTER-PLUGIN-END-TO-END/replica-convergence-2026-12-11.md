# Replica convergence after the coordinator returned

## Live evidence

At 02:04 UTC the g1-m18 daemon was PID 23667, running `c565b09e61d2`, with a 2.3-second lock heartbeat, local store `ok`, and shared-source trust `blocked`. Its fresh failures included `blocked-publish-lag`. Evidence is in `20261211T020449573Z-85472-h9vlad`.

The configured store was mounted and the g1-server attestation was fresh. The coordinator's own journal cursor was 1258 in its attestation and 523 in the local attestation. The local attestation reported `sync: false`, ten incoming entries, and publisher protocol 2. The g1-server view was still marked stale with pending stage objects and older publisher holds. The explicit local retirement record, read in `20261211T020733798Z-94054-p57e1f`, attributes the pause to g1-server and records stale republication of HEAD content over an uncommitted tiers file. A re-admission would resume incoming apply and trigger a full scan. This check made no write to the coordinator store or origin records and did not signal the daemon.

The regular status query stalled and only that foreground query was cancelled in `20261211T020725541Z-93629-3e9k3u`. The workspace verification command deferred to the live daemon's lock. The direct attestations establish that the coordinator can be reached while the local replica remains behind.

## Preservation

The 290-file Raster checkpoint under the ticket's ignored generated directory was written and read back with SHA-256 verification in `20261211T020550564Z-88519-xjd75u`. It includes the 126 curated production and fixture paths and the changed ticket files. A separate [source lineage check](raster-source-lineage-preservation-2026-12-11.md) compared all fourteen selected adaptive inputs byte for byte with the running held guest cut. Of the 126 source paths, 118 matched that cut and eight corresponded to later documented worker and cache changes. The two untracked Raster files were included.

The g1-m18 conflict reader returned 870 historical lost versions including 228 Git metadata paths. Forty-one records overlapped checkpoint paths. Latest overlapping entries were older than the current checkpoint and the held Browser preparation. The generated reporting copy preserves their hashes, times, path identities and retrievability. No conflict was acknowledged and no lost version was written over a worktree file. The held managed Browser build completed Cargo compilation from the pinned cut in `20261211T020725541Z-93629-3e9k3u`.

The supported conflict export restored all sixteen distinct retrievable Raster conflict versions dated December 10 UTC or later into the ignored generated directory. Each recovered file matched its recorded SHA-256 in `20261211T020701016Z-92380-qsjugd`. All worktree paths stayed in place. The other versions remain available in the replica's conflict store.

## 02:53 UTC recheck

The mounted coordinator store answered immediately. The fresh g1-server attestation reports zero incoming entries and server cursor 1333, while also retaining publication holds and missing-stage-object diagnostics. Local g1-m18 remains explicitly retired, with synchronization disabled, ten incoming entries, and server cursor 523. The same daemon PID 23667 still reports a healthy local store and blocked shared-source trust with publication lag. The official native test also reported that its own process skipped the shared store after the network-volume consent gate. No recovery record was changed and the preserved work remains available locally.

## 03:06 UTC coordinator journal check

The server attestation advanced to segment 1336 and g1-m18 remained at 523 with synchronization disabled. A bounded read of server segments 1330 through the observed byte offset of 1336 inspected 28,341 complete events, totaling 8,436,701 bytes, in `20261211T030553046Z-57153-kwsxra`. Four curated paths differed from recent coordinator publications. They cover the native capacity selector and its Rust tests, hydration diagnostics, and the cache collection command. This comparison covers only the specified coordinator journal range.

The twelve ancestor, coordinator and local blobs for those four paths were captured below the ticket's ignored generated directory and verified against their recorded SHA-256 digests in `20261211T030657190Z-58369-jcfghc`. Both sides remain available for review. The live files and published contents were left in place during comparison.

The 03:06 local checkpoint was independently read back and verified in `20261211T030606098Z-57446-zj3h64`. It includes 133 curated source and test paths plus 844 ticket files. SHA-256 `8dd707bb5e3878f13c81ce523a39b2fcfe033e4125b5e346c16c150b17943d29`.

The shared admission change and the local version agree on recognizing the light-lane verdict. The local selector adopts the coordinator's smaller-grant outcome label and retains the physical-room and transition checks. The remaining coordinator integration test refers to a fixture unavailable locally. The hydration and cache GC variants have unresolved companion dependencies. Exact copies and the review are retained in the ticket. [Admission comparison](capacity-light-lane-admission-2026-12-11.md) and [hydration and cache GC comparison](coordinator-composition-audit-2026-12-11.md).

## 03:25 UTC follow-up

The 03:16 attestation showed g1-server at segment 1354 and g1-m18 at 523, with ten incoming entries, synchronization disabled, and retirement still active in `20261211T031601771Z-71050-mfeu0m`. A follow-up journal read in `20261211T032349505Z-80068-9fmcs6` inspected 90,443 events and 30,703,253 bytes. It advanced from the prior observed offset of segment 1336 to the budget limit at segment 1359 while the observed head was 1366. Sixty of 62 matching paths differed byte for byte. The selected close and archive publications have no base digest. Their publication timestamp establishes ordering in the journal and leaves source ancestry open.

The updated local checkpoint was independently read back in `20261211T032532474Z-82673-8dkieg`. It includes 137 curated source and test paths plus 846 ticket files, with SHA-256 `d75dcc93f12674643c9704c055b00c43378e6e6bce4148ad581e27401bdcb8d8`.

## 04:13 UTC follow-up

The last direct attestation at 03:31 UTC showed a fresh g1-m18 record with synchronization disabled, ten pending incoming entries and server cursor 523. The coordinator had reached segment 1370. The g1-server attestation read at 04:13 returned a stale NFS file handle in `20261211T041329355Z-63321-srj4fy`. Both previously observed versions and the local checkpoint are retained. The capture does not establish a newer authorization to resume replication.

## 04:22 UTC follow-up

The NFS attestation was readable again in `20261211T042206672Z-77322-mxl2t3`. Both attestations were under four seconds old. The coordinator had reached segment 1381 at byte 1,149,061. The g1-m18 cursor remained at segment 523 at byte 89,267 with synchronization disabled. The coordinator-issued retirement record still says `retired: true`.

The refreshed local checkpoint in `20261211T042212961Z-77428-1vxg23` verified all 994 members by SHA-256 after archive readback, covering 141 curated sources and tests plus 853 authored ticket files. Archive SHA-256 is `ffca08279d537307b785b7afb5b37942fd02605ea9aa37e0bbf977a0187d9952`.

## 04:27 UTC coordinator publication review

The bounded comparison `20261211T042551629Z-85625-rzui9y` processed 94,962 complete events and 31,950,050 bytes from segment 1359 through the attested head at segment 1382, byte 239,348. Forty-three curated paths appeared and 29 differed by SHA-256. The archive in `20261211T042659676Z-88422-x8rdy3` retains both exact versions for all 29, verified by readback. The latest differing events carry no base digest. Archive SHA-256 `886ffb845b33be814dc66c1657d41374046571b27b04862c31f53f18c0503076`.

## December 12, 04:02 UTC

Fresh attestations in `20261212T040141047Z-91282-9n5cmd` and `20261212T040246931Z-92397-p4q1id` report synchronization enabled on both g1-m18 and g1-server. The local daemon had restarted as PID 69220 and reached coordinator segment 1461, byte 1,070,075. The coordinator was in the same segment at byte 1,274,600. The older coordinator retirement record still exists. The new daemon and live attestations establish current progress.

The readback comparison in `20261212T040155931Z-91614-066cuo` found 137 of the 141 curated paths byte-identical to the December 11 checkpoint. All four differences belong to the independently verified local Browser wake and acknowledgement changes. The refreshed archive in `20261212T040238509Z-92324-d66gbb` passed SHA-256 readback of all 999 files, including all 141 curated sources. Archive SHA-256 `6ab77cca316e8477869d465fcf4ab61d0a5a5d6247ff848f1c24ec67fdca6f48`.

## December 12, 04:41 UTC

Both replicas reported synchronization enabled in `20261212T044103122Z-58182-xhzozd`. The local cursor had advanced within segment 1461 to byte 1,276,683 while the coordinator reached segment 1463. The checkpoint in `20261212T044019905Z-56294-ykb1q1` read back all 1,014 members, including 153 curated sources and tests. SHA-256 `109f4ce8669986b3d546fa67482587ee4afbd43be53abdd40d19604c45ebde55`.


## December 12, 05:03 UTC

The supported status query `20261212T050227791Z-90611-3c9ijt` reports g1-m18 synchronized with daemon PID 97334 and a local convergence record with zero items. The old coordinator retirement record remains visible. The same query's per-origin statistics report 8,475 outstanding g1-server events, so the local convergence record and current coordinator lag describe different observations.

The source comparison `20261212T050037946Z-88015-2iq9su` found 150 prior curated paths byte-identical to the 04:40 checkpoint and three changed paths. The subsequent diff `20261212T050052387Z-88378-3xd04o` attributes the compiler and playground command differences to the verified held-source recovery and the browser-worker change to the original failure path. The current local checkpoint `20261212T050132568Z-89260-yt4nos` verified all 1,021 archived members by SHA-256 readback, including 158 curated paths. Archive SHA-256 is `02f7789c114a14c4f24da63f0d58154181330be52978b22e61f55b6ee2ae83ca`.

The conflict reader `20261212T050238315Z-90824-utm7zu` returned 811 entries with g1-m18 as loser. Twenty-six match curated paths. The newest was recorded on December 10 at 10:59:59 UTC, before the latest local checkpoints (`20261212T050301404Z-91531-mpdnnn`). No conflict was acknowledged and no conflict bytes were applied to live sources.


The local recovery bundle survives ticket cleanup. It combines the checkpoints, preserved coordinator variants, and recovered local conflict blobs. Run `20261212T051523630Z-12642-k1yl4m` verified all 60 members against the included SHA-256 manifest. The bundle SHA-256 is `2819feeb5b505ae665d218b17bbc6d767694eee0b18cb168adc153295072497c`. [Local recovery bundle](</Users/ueli/Library/Application Support/semio/replica-recovery/RASTER-PLUGIN-END-TO-END/2026-12-12-convergence.zip>).


At the next recheck (`20261212T051538335Z-12896-c6qs9r`), g1-m18 still reported synchronization enabled, a live replacement daemon, and a local convergence record with zero items. The coordinator stream was 8,596 events ahead and the historical retirement marker remained. All 158 curated paths matched the 05:01 checkpoint byte for byte. The check made no coordinator writes or forced replica operations.


## December 12, 05:27 UTC

The direct journal-tail read in `20261212T052638263Z-31848-xfb7b6` found both attestations with synchronization enabled and on coordinator segment 1463. The captured server offset was 1,152,172 and the local offset was 1,111,657. The review read 8,008 complete events across 2,343,738 bytes from the previous checkpoint cursor. Of those, 131 followed the captured local cursor, with no pending curated path. Eighteen curated paths appeared earlier in that range and seventeen coordinator versions differed from the local bytes. Those versions were behind the captured local cursor.

The supplemental recovery archive contains both SHA-256-verified versions of all seventeen differences and both new archive-export inputs. Readback verified its 37 members (`20261212T052739601Z-33286-x115q1`). Bundle SHA-256 `4103435b83e4f3f83a6fba77e9aae31f7d907030c02534ebd98ba3438ea327f6`. [Coordinator-tail recovery bundle](</Users/ueli/Library/Application Support/semio/replica-recovery/RASTER-PLUGIN-END-TO-END/2026-12-12-coordinator-tail.zip>).


The final observed attestations in `20261212T053647988Z-45967-mavtag` showed both origins still synchronized on segment 1463. The server offset was 1,218,858 and g1-m18 was at 1,111,657. The direct read of that 107,201-byte suffix found 285 unapplied events and zero curated path overlaps.

## December 13, 03:00 UTC

The repository store was reachable, synchronization was enabled, and replacement daemon PID 47879 was running. The status still listed g1-m18 as retired, 876,491 incoming files queued, and 4,899 previous files preserved in the local recovery store. The coordinator journal had 1,431 events ahead of this worker. The earlier adoption dry run reported 6,765 conflicts. The recovery bundles above and subsequent local Raster source checkpoints remain the basis for reconciliation. The status query did not mutate the index, checkout, or coordinator.

## December 13, 03:53 UTC

The store was reachable and the supervisor-managed replica was running as PID 8093. Synchronization reported enabled. The origin remained retired, with 876,491 incoming entries and 4,899 previous versions preserved. The coordinator journal had 1,540 events ahead of this worker. The latest local Raster changes have a separate [20-file SHA-256 checkpoint](raster-selection-source-checkpoint-2026-12-13.md). The status query and checkpoint did not change shared content or the Git state.

## December 13, 04:36 UTC

The store was reachable, synchronization was enabled, and daemon PID 8093 was live. The origin still reported retired with 876,491 incoming items and 4,899 previous versions preserved. The coordinator journal was 1,597 events ahead. Managed local Raster work continued with the earlier preimages and checkpoints retained. No rejoin or adoption was performed.

## December 13, 04:54 UTC

The repository store stayed reachable with synchronization enabled. The supervisor had already replaced the daemon again, with PID 32748 running. The g1-server retirement record still names stale-base writes as its reason. The supported status check 20261213T045415986Z-37406-3u4h86 found 876,491 incoming items, 4,899 previous versions preserved and 1,631 coordinator events outstanding. No rejoin or coordinator state change was performed. The new [Raster escape and Wand checkpoint](raster-escape-and-wand-checkpoint-2026-12-13.md) records 30 local source hashes.

## December 13, 05:10 UTC

Fresh attestations from g1-m18 and g1-server both report synchronization enabled and publisher protocol 2. They are in the same coordinator journal segment, 1464, with local offset 1,087,245 and coordinator offset 1,099,114. The bounded direct read in 20261213T051048615Z-50083-8p0e78 counted 3,161 complete journal events in that segment and 31 after the captured local offset. None of the events touched the 30 curated Raster source paths. This shows coordinator input progress since the preceding check. The explicit retirement record and other incoming queues still apply. The inspection did not rewrite or acknowledge any origin or worktree content.

A second SHA-256 readback in 20261213T051118524Z-50485-zj7x81 checked every entry in the new 30-path checkpoint. All matched. Fleet status still reported zero ready workers, so Raster compilation continues locally.

## December 13, 05:29 UTC

A durable read-back-verified local archive now preserves the 30 selection source checkpoints and the three files for the newly corrected Bucket grant. Run 20261213T052926836Z-63810-ai9iho verified each of the 33 stored source SHA-256 values. The archive's SHA-256 is `47acac309e7fd85256ed6d51f7050258084d23a39bbf396e99d14e4539133682`. [Selection and Bucket recovery archive](</Users/ueli/Library/Application Support/semio/replica-recovery/RASTER-PLUGIN-END-TO-END/2026-12-13-selection-bucket.zip>).

## React Brush recovery checkpoint

Three React source and fixture paths for the bounded Brush draft were copied to `2026-12-13-react-brush.zip` beside the selection and Bucket checkpoint. The archive was read back byte-for-byte against the captured inputs and each live file was unchanged on a second read. Run 20261213T054303180Z-73721-ijwdgl verified SHA-256 `6fb3e5ff7aa5bd7e5a738e0f6f684ee64b127111024e2969e3147767f59af938`.

The later read-only attestation 20261213T055419558Z-82439-54qt9w reported g1-m18 synchronized with a healthy store and a converged local record. Supervisor PID 79529 was running. This observation concerns the local record.

A second local recovery checkpoint captured the sweep, its native fixture and the addressed Raster stroke test, five files in `2026-12-13-raster-stroke-sweep.zip`. Run 20261213T060303045Z-88318-j8c61s verified byte-for-byte readback with SHA-256 `65681deede9de22c9df0257b4d2bbcc66a17feb6f6bf8eecc572f57c9696b444`.

The later attestation in 20261213T061302000Z-96012-e57p12 reported g1-server reachable and active again, and the local g1-m18 origin marked retired despite a running, healthy daemon and a local converged record. The current Raster stroke command, schema, and worker bytes were preserved in a 14-path archive in the local recovery store. Run 20261213T062014131Z-1887-7ylgbp confirmed byte-for-byte readback and matching working sources, SHA-256 `93f6fd3c41281486bdd25d86641b4009e37a52fb779354e701f5395121f9bcfb`. No replica adoption or coordinator record change was made.

## December 13, 06:20 UTC — Retired Origin Audit

Read-only status and store inspection found the m18 retirement record still set by g1-server for stale-base writes. The Rust status implementation deliberately sets lag to zero for the own origin and retired origins (`replica-verbs/📋️status/📊️facts/🦀️.rs:139`); neither `sync: true` nor the local converged record proves that current local changes were published or that the coordinator has received them. The m18 head remained at HLC `1797000095896-000000-g1-m18`, while the reactivated server head was `1797142456183-000000-g1-server`. Fresh status reported 1,885 server events and 710,857 bytes behind, 876,491 incoming items, and 4,899 locally preserved lost files (status call issued during this audit). Counts are time-specific.

The m18 retained journal segments were scanned for three curated Raster paths in run `20261213T062056135Z-2359-7vprgl`: current command SHA `7200506cb4c5b74528020bb17a184d852173c68bdee9232b70a625b4f99b115a` and schema SHA `4ed5f4aef8e6c53d3076220e0f728b948e820b760d3563b269146ea92aa0c2a2` had no m18 event in those segments; current work SHA `9fdc319ff61c96dd21a891c3689c30475132b08de34794c9e31fcce07b20b100` differs from the last m18 event SHA `41d743b9a5e38cce2fd8b0074b17e3014fc46f9255b8a4f224db035ef4301afc` at HLC `1796653244415-000004-g1-m18`. This is evidence about retained m18-origin events, not proof that no other origin has the bytes. The separately verified 14-path recovery archive above remains the concrete preserved copy.

The current native daemon source gates its normal turn on reachable store and sync enablement, not the local retirement record, and calls both publish and follow (`replica/🏃️daemon/🦀️.rs:210–214,272,303`). Its journal reader enumerates all origins (`replica/⚙️engine/🦀️.rs:143–155`). Retirement does exclude m18 from fleet eligibility and compaction safety participation; it must not be described as a hard I/O fence without observing the running binary. Follow attempts a three-way merge and keeps conflicting bytes in the local recovery ledger; a queued manifest path is not published until settled (`⚙️engine/🛬️follow/🦀️.rs:78–95,110–121,164–172`; `⚙️engine/🦀️.rs:383–388`). No claim is made that this particular backlog is progressing.

The non-destructive next step is a fresh `repo replica join --adopt --dry-run --sample 1000 --language en` after the active build is preserved, recording its conflict/stale/edit samples and current heads alongside the existing recovery checkpoint, then coordinating a path-by-path recovery plan with the retirement owner. The prior dry run showed 6,765 conflicts and is not authority to force adoption. Actual `join --adopt` rejects an already joined tree with `state.ckp` unless resuming an adoption (`🧲️adopt/🎬️commands/🦀️.rs:49–66`); its execution modifies files and store. Do not remove state, clear retirement, seed or force adoption as a shortcut. `repo replica verify --json` is not a strict read-only substitute here: its shared lock helper saves state after the comparison (`🔁️replica-verbs/🪪️identity/🦀️.rs:50–60`) and contends with the live daemon. No recovery, rejoin, compaction, Git mutation or origin record change was performed in this audit.

## December 13, 06:26 UTC — Coordinator Pending Window

Fresh `repo replica status --json` reported g1-server active and 1,912 events / 720,501 bytes behind, with m18 still retired and 876,491 incoming items. Its captured g1-server head was segment 1464, byte 1,203,946, HLC `1797143002933-000000-g1-server`. Run `20261213T062644936Z-11561-2ie3t8` reconstructed the entire reported pending byte window in that segment: bytes 483,445 through 1,203,946, beginning on a newline boundary, yielded exactly 1,912 valid JSON events and zero malformed records. None touched the 180 distinct current paths drawn from the 14-file stroke-command archive, the selection/Bucket archive, composite archive, React Brush archive, stroke-sweep archive, and all current Raster IO files. Both curated 30-path Wand/Escape and 24-path selection checkpoint tables are entirely included (`20261213T062654242Z-11798-zqfy6b`).

A separately captured fresh m18 attestation cursor at byte 1,133,951 to that same server head yielded 170 complete events with no overlap (`20261213T062628538Z-10904-6mh0yr`); its cursor is newer than the state used by the status lag calculation, so the two windows answer different questions. The server head was unchanged across that bounded read. m18 retirement remained present and the server retirement file absent at the check. These findings cover this captured coordinator journal range only, not the folded store, other origins, or later events. No journal, cursor, origin marker or worktree content was changed.

## Fresh adoption dry run

Run 20261213T062309802Z-5730-4193a7 completed its read-only adoption plan. It reported 6,995 conflicts and 424 paths with local work and confirmed that nothing changed. A real adoption would select fleet versions for those conflicts and move the local versions away from their current paths. No adoption, publication, retirement-marker change, or source overwrite was performed. The exact g1-server pending journal window was separately audited before this result, with zero matches in the 180 watched Raster paths. The verified local recovery archives remain available, and preview testing and native build work continue on the live source.

The same dry run identified 1,631 staged paths that a real adoption would replace and could not establish the relation between the local and fleet Git tips. The daemon status confirmed the coordinator's stale-base retirement is still active, and reported around 1,941 pending g1-server journal events. The seven sampled Raster paths reported as new local work were archived with byte-for-byte readback in `2026-12-13-raster-local-only-sample.zip` (SHA-256 `5f84eb7b0586bf2107a479a608624f2c16e2a5bf51beb35e6a527ae62678eeb1`, run 20261213T063731532Z-25818-dpse9e). The later Brush release boundary and Bilinear test changes were similarly preserved in the four-path `2026-12-13-raster-release-boundary.zip` (SHA-256 `64143551ace036709208ff9e84a6795a574c517b5183ef01ff2d6b81efeec88f`, run 20261213T063541718Z-24507-s3113t). Both are in the ticket's recovery directory under Application Support.

The subsequent React unmount cleanup and its fixtures have their own exact three-path recovery archive, `2026-12-13-raster-retired-brush.zip` (SHA-256 `d309c841be8fa3fcc1fd6186dfeaf6e0a1e90ca16868c6e3826a51b6cfad6032`, run 20261213T064212876Z-29211-3bimqn).

## December 13, 06:57 UTC — Journal follow-up

The 22,691 bytes appended by g1-server after the prior checkpoint held 62 complete events. None referred to the Raster plugin, React Paint2dHost or canvas picker, shared pixel editing, or the mounted publication pump (20261213T065643821Z-38950-3esbs2). The later m18 attestation cursors left 11 complete g1-server events and one g1-m07 event to their captured heads, with zero watched path matches (20261213T065701146Z-39155-ndwswu). A cursor observation covers only that journal range. It does not establish that the folded store or staged work was safely reconciled.

The picker interaction fix was preserved outside the working tree in `2026-12-13-raster-layer-picker.zip`, verified by exact readback (SHA-256 `14e38e5035f310560077d819ad9b3780e2aede8e87ca40a36e3a7d285a865e15`, run 20261213T065533840Z-38096-7hrhr1).

The final picker keyboard code and test fixtures were preserved in `2026-12-13-raster-picker-keyboard.zip` with exact readback for all three files (SHA-256 `e34d4897a08e2a6b50397842edca704de860ec8f2d747de3c46a59e5f40e8f0d`, run 20261213T065949367Z-41100-f3msep).

The corrected 16,310-byte native Raster paint-stroke test was copied out of the replica and read back byte-for-byte in run 20261213T074752487Z-87968-822dvo. The recovery file is `2026-12-13-raster-paint-stroke-native-test.rs` with SHA-256 `1a20d6be40182668e911bdab6a5f19ef3a6fc5e9f5c626b07c54535f3a621588`.

A later read-only status at 07:49 UTC still showed the store reachable, synchronization enabled, daemon PID 36040, and coordinator retirement for g1-m18. The reported g1-server lag was 2,031 events. No state was adopted on the local worker.

A follow-up read at 08:13 UTC checked the complete g1-server interval from byte 1226637 through byte 1257820 in segment 1464, HLC 1797149480434-000000-g1-server. It matched 74 journal events and 0 path overlaps across the Raster plugin, framework pixels, and the typed worker source. The store head held steady across the read. The recovered byte-retirement and worker changes remain in the local recovery store.

A later bounded g1-server check compared the complete 108-event tail of segment 1464 from byte 1226637 through byte 1271413 against the four touched React measure and input-owner paths. It found 0 overlaps. The server head held steady across the read.

The 08:54 UTC read-only replica status still showed g1-m18 retired, its store reachable and the supervisor-managed daemon running as PID 90462. The store reported g1-server lag of 2,100 events. A separate bounded read checked the 18 complete g1-server events in segment 1464 from byte 1271413 through byte 1278705 against the eight new React routing, Paint2d cancellation and PNG decoder files. It found zero overlaps with a steady head. The eight paths were saved outside the working tree and read back byte-for-byte (`2026-12-13-png-routing-pixels-brush.json`, SHA-256 `63b775b12b5cd325879bdf7cc4d1987d56e3e4864b4c040cd23b0735545f8fcd`, run `20261213T085530088Z-93577-fkqukn`). No replica state was adopted.

A native CLI audit found no supported per-path publish or converge command for the retired worker. The engine's internal `publish_paths` is unavailable through the CLI, restore is scoped to deleted files, and join/adopt acts across the worktree without a path selector. Full convergence remains blocked on a coordinator-supported safe reconcile.

The 09:28 UTC follow-up checked 50 complete g1-server events in segment 1464 from byte 1278705 through byte 1298399 against the scoped cancellation implementation and maintained worker fixture. It found zero overlaps with a steady head. All three paths were copied outside the working tree and read back byte-for-byte (`2026-12-13-flatten-cancel-handoff.json`, SHA-256 `1c958cedd94d72d6688bb03371722313b2af3e8750248ac964f01154dc1a7f17`, run `20261213T092829194Z-18508-xz4iie`).

## December 13, 10:17 UTC — Current Coordinator Tail

Read-only `repo replica status --json` reported g1-m18 still retired by g1-server, synchronization enabled, store reachable, daemon PID 54624 running, 876,491 incoming entries and 4,899 preserved prior versions. The local convergence record had no items, but the same status reported g1-server 2,227 events / 846,380 bytes ahead; the local record does not establish fleet convergence.

A bounded read of g1-server segment 1464 from byte 1,305,840 through captured head 1,329,825 found 59 complete valid events, with a newline-aligned start and no partial final event. A broad scan found no event containing Raster, clipboard, reserved-import, worker, full-operation or StepContext path terms. The head was unchanged before and after the read (`20261213T101755106Z-70933-otebhx`). This is no overlap in that captured journal tail, not proof about older unapplied events, other origin journals, local/fleet conflicts or the folded store.

Current `repo replica --help`, `join --help`, `conflicts --help` and `verify --help` show no per-path safe reconcile. `join --adopt --dry-run` remains a whole-worktree planning interface; a real join/adopt and conflict acknowledgement modify state. The repository still has internal `publish_paths`, but the inspected CLI does not expose a safe per-path converge command. The earlier warning that `verify` may save state still applies; it was not run. No replica join, adoption, retirement change, file preservation, Git mutation or other state change was performed.

## December 13, 10:52 UTC — Coordinator Tail

Read-only run `20261213T105238621Z-4420-qf0lsa` inspected g1-server segment 1464 from byte 1,329,825 through captured head 1,346,657 (HLC `1797159064786-000000-g1-server`). The start and end were newline-aligned, all 41 events parsed, and the head was unchanged before and after the read. No event path directly matched the Raster clipboard or retained import trees or the React named-check-in/input-funnel source. One event changed the framework Pack borrowed-document encoder cursor, a potentially shared dependency, not one of those direct paths. This bounded observation does not establish convergence of older pending events, other origin journals, local/fleet conflicts or the folded store. No adoption, publication, Git mutation or daemon restart was performed.

## December 13, 11:27 UTC — Coordinator Tail

Read-only inspection of g1-server segment 1464 from byte 1,346,657 through 1,353,957 (HLC `1797160922275-000000-g1-server`) found 18 complete events and 0 matches for watched Raster, clipboard, compositor, import and shell paths. The captured server head held steady. Existing local changes and worktree contents remain in place. This observation covers the specified coordinator journal interval.

## December 13, 11:43 UTC — Preservation Check

Read-only replica status `20261213T114222344Z-51704-yiz87a` confirmed g1-m18, reachable store, sync enabled, daemon PID 6036, and the coordinator retirement still active. The complete g1-server interval from byte 1,353,957 through 1,363,993 (HLC `1797162164683-000000-g1-server`) contained 25 events and 0 direct matches for the watched Raster, clipboard, compositor, import and shell paths. The server head was stable during the read. The local clipboard source and test changes have separate readback-verified archives: six paths in `2026-12-13-raster-clipboard-placement-and-collab.json` and eight in `2026-12-13-raster-system-png-shell.json`. Both are under the ticket’s recovery directory. No worktree adoption, publication, marker change or Git mutation occurred.

The six compact Paste source and fixture inputs have a readback-verified local recovery copy in `2026-12-13-raster-compact-paste.json` (SHA-256 `91c9f961be9ee312b59fc19fa583afadfa033567f249f02372cabe5b76334d84`, run `20261213T120140485Z-47710-1il42p`). No replica publication or adoption took place.

## December 13 Host Attestation

Native status `20261213T124226574Z-92106-xahip6` reports g1-m18 synchronized configuration, reachable store and a fresh daemon record for PID 90928. The authoritative origin remains retired by g1-server and has 876,491 incoming items with outgoing unknown. Its separate zero-item convergence record cannot establish folded tree equality in this state. Read-only coordinator-store attestation `20261213T124318688Z-93020-ywf3ay` observed current publish level 2 and a heartbeat 17 seconds old with the exact code digest in daemon health. No broad adoption, unretirement or checkout mutation was performed. The earlier preview detected 6,995 conflicts, so both existing local work and verified coordinator changes are preserved pending safe reconciliation.

Native read-only runs `20261213T134834699Z-59270-0o0j0m` and `20261213T134853408Z-60885-qdpd6i` confirmed the same publish-level-2 code on running daemon PID 57020. At 13:48 UTC the store remained reachable with sync enabled, 876,491 incoming entries, 4,899 preserved prior versions and the active g1-server stale-base retirement. The coordinator origin had 2,466 retained events ahead. The local zero-item convergence report and fresh backlog heartbeat are separate from folded-tree equality. No worktree or retirement state changed.

Ten exact local files covering the Cargo receipt fix, managed stage forwarding, graph service identity and Hub target declaration were retained outside the shared worktree in `2026-12-13-cargo-stage-and-hub-ownership.json`. Archive SHA-256 `d557b1fe8faed3e4774c1deab463ce6e776b0f6b4be760a1fd5b10fefa6faa0d`. The verifier compared every decoded entry to the still-live source after writing the archive (`20261213T140341015Z-53189-ya8ibu`).

## December 13, 14:05 UTC — Bounded Coordinator Tail

Read-only inspection `20261213T140538560Z-61479-lbo5pp` captured g1-server segment 1464 from byte 1,369,886 through 1,432,317, head HLC `1797170523541-000000-g1-server`. All 151 events parsed and the end was newline-aligned; the coordinator head was unchanged before and after the read. No event directly targeted the Raster plugin tree, Hub tree, or repository build-tooling trees containing the lane retention, Cargo session, stage-run, or graph-resident work. Eleven repository-source events targeted replica supervisor, entry, engine and tests; these are separate from the watched build-tooling paths.

This only covers that one retained origin interval. It does not establish a folded fleet head, cover other origins or older pending events, or authorize publication or adoption. The preceding read-only status showed g1-m18 remains retired by g1-server. No replay, join, adoption, or source changes were performed.

Nine exact signed clipboard and oversized PNG notice source and fixture files were retained outside the shared worktree in `2026-12-13-signed-clipboard-and-oversize-notice.json`, SHA-256 `a318b30442be47d1c2048dff31b610f36063f339d89f31f7545422dd389c7b0c`. Every entry matched the live bytes on readback (`20261213T141814675Z-18198-uqmee7`).

## December 13 follow-up at 15:52 UTC

Read-only status run `20261213T155247805Z-89975-24feka` identified this machine as g1-m18, with the restarted daemon running at PID 52149 on code `5b809c526004dc070e57034c24685b2e7561d4142696ac8acb02e93d4dc6289e` and the coordinator reachable. The origin remains retired, the incoming count is 876,491, the preserved-entry counter is 4,899, and the g1-server forward cursor reports 2,624 events behind. The local no-item convergence record applies only to its local check. The earlier stale-base adoption safeguards remain in effect.

## December 13 follow-up at 16:20 UTC

Read-only status `20261213T162020223Z-48596-3ycvrg` found g1-m18 reachable with replacement daemon PID 96093 and the same verified code. The coordinator forward cursor is 99 events behind, materially closer than the previous 2,624. The worker remains retired and the unapplied incoming queue is now 878,851. The 4,899 preserved-entry counter is stable. Receiving the coordinator stream does not establish applied or published equality. No adoption or reset was run.

## December 13 follow-up at 16:54 UTC

Read-only status `20261213T165436686Z-14926-81khu8` verified reachable g1-m18, daemon PID 96093 and the same upgraded code. The worker remains retired, with 878,851 pending incoming events and 4,899 preserved entries. The coordinator forward cursor reports 173 events behind. Three live normal React pointer source and fixture files were read back independently from the local recovery archive in `20261213T165228078Z-13414-w61pqa`. Three temporary native selection compilation inputs were restored byte-for-byte, verified in `20261213T165316028Z-13953-dgkdgp`. No replica adoption or reset was run.

## December 13 follow-up at 17:12 UTC

Read-only status `20261213T171205681Z-27478-t9ua5h` found g1-m18 reachable with replacement daemon PID 18688 and the same upgraded code. The worker remains retired. The unapplied incoming queue is unchanged at 878,851, the preserved-entry counter is unchanged at 4,899, and the forward coordinator cursor was 176 events behind. The isolated native selection build and failure-revalidation preflight made no live product source changes.

## December 13 follow-up at 17:39 UTC

Read-only status `20261213T173936945Z-87298-mkvtj3` confirmed g1-m18 reachable, daemon PID 18688, and the same upgraded code. The worker remains retired, with 878,851 unapplied incoming events and 4,899 locally preserved entries. The coordinator forward cursor reports 201 events behind. No join, adoption or reset ran.

## December 13 follow-up at 17:59 UTC

Read-only status `20261213T175940503Z-52430-esa1cs` confirmed g1-m18 reachable with daemon PID 18688. The coordinator retirement remains in force and 878,851 incoming events remain unapplied. The three updated React keyboard selection and accessible help source and fixture files were read back byte-for-byte from the independent local recovery archive in `20261213T180055499Z-55280-jemo6x`. Archive SHA-256 `40d6ba09e494d232e2cfb26e969da03bd0fca9ce4b4fc67760dd365a53a23aa0`.

The exact renderer deferred-input fix was also read back from an independent recovery archive in `20261213T180647150Z-79254-2hwakf`. Archive SHA-256 `bfad1b4bbfb4b61f5667717592acfb9948c8edf82b4bae292418f4aa09da7f93`.

The focused repository config diagnostic source and maintained neutral fixture were independently read back in `20261213T182249671Z-7942-tvq4tk`. Recovery archive SHA-256 `8a759034cc737d2494b755a43c805590ac0474c835b9c699601612bdbe4e8a1d`.

The five signed guest-refusal source and maintained test files were preserved and read back in `20261213T183128216Z-16388-1v7hjr`. The independent local archive SHA-256 is `5a3c4f5bb9fadf219cb14b07fe8922320d6e16b33fc382b4346c97cd1612d4da`.

## December 13 follow-up at 18:39 UTC

Read-only status `20261213T183905790Z-21686-wowefq` found the coordinator reachable and g1-m18 still retired by g1-server, with 878,851 incoming events unapplied. The supervisor reports replacement daemon PID 58847. No local join, reset or adoption was run.

## December 13 follow-up at 18:57 UTC

Read-only status `20261213T185715441Z-51017-v9n4u1` confirmed g1-m18, running replacement daemon PID 58847 and a reachable coordinator. g1-server continues to mark the local origin retired for stale-base publishing, with 878,851 incoming events unapplied. No join, adoption, retirement change, or reset ran. The active Raster browser and compiler probes use the existing local source and separate generated outputs.

## Local Wand Feedback Recovery

Independent readback `20261213T192109006Z-82971-hxlyl9` verified pre- and post-edit hashes in the three-file Wand feedback recovery bundle and matched every live candidate byte. The generated recovery JSON SHA-256 is `50840d529be7895ea1d8e054cf09577e5f7bf27a2acd8ee70663074678a06b31`. The promotion compared the live sources again immediately before replacement. The local coordinator retirement remained in force.

## December 13 follow-up at 19:47 UTC

The repository fleet worker report showed zero ready or idle workers, four working, eleven silent, three offline and one absent. Its offload section reported zero fleet completions in the returned aggregate and active infrastructure fallbacks. The Raster release and staged checks continue through native local repository commands. The worktree has not gone through a join, reset or adoption.

## December 13 follow-up at 20:05 UTC

Read-only `repo replica status --json` reports g1-m18 reachable, daemon PID 21888, health code `5b809c526004dc070e57034c24685b2e7561d4142696ac8acb02e93d4dc6289e`, and store `ok`. The local `retired` object says it was retired **by g1-server** for stale-base publishing; the g1-m18 origin row is retired=true. The g1-server row instead says retired=false, rejoinRequired=true. The queue is incoming=878851 and outgoing=null; lost=4899; health trust verifiedMs=null; disk short=true. The local `converge` record has status converged, empty items and atMs 1797192292885, but this is the outcome of an empty convergence plan, not a tree equality or drained-queue assertion (`🔁️replica/🧩️converge/🦀️.rs:57–58`). The replica status schema says a retired origin’s daemon publishes and applies nothing until re-admitted (`🔁️replica/🧬️schema/🔣️.json:349`). Reachability and the convergence record therefore do not establish that incoming events were applied, that outgoing edits are published, or that the tree is safe to reconcile. The captured snapshot can change after observation.

Current supported command help still exposes whole-tree `join --adopt --dry-run` and `verify`; neither exposes a path-scoped reconcile. `restore --path` is for deleted files, not three-way reconciliation of divergent edits; conflict inspection can export retained lost bytes but does not drain incoming events. Earlier dry-run was large and unresolved; it was not rerun. No loss-free non-global apply/re-admit mechanism was established. Preserve local and coordinator versions and require the replica owner to resolve the existing guarded backlog and conflict evidence; do not infer safety from the newer daemon code alone. No join, adoption, retire, reset, verify, new dry-run or remote state change was made.

## December 13 follow-up at 21:31 UTC

Read-only status `20261213T213128184Z-95130-4z95kb` again returned retirement by g1-server and 878,851 incoming events. The daemon health code matched the prior replacement. The empty plan still reports converged while the received changes remain unapplied. No re-admission, adoption or reset was attempted. The exact nine guarded Raster production edits and recovery artifact have separate custody in `cancel-publication-race-2026-12-13.md`.

## December 13 follow-up at 21:45 UTC

The repository fleet worker report again showed zero ready or idle workers, one working, thirteen silent, four offline and one absent. g1-m18 has a stale readiness record. The current native Raster release continues in the local, managed Cargo lane. No remote action or destructive worktree operation was taken.
