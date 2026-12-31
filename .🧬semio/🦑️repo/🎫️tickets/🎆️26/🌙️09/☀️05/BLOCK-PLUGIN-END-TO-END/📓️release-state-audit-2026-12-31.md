# Release state audit — 2026-12-31 16:07 UTC

Local run receipt inventory after 2026-12-30 19:49 UTC contains no completed fresh Block or Puzzle release producer, mounted handoff or promotion identifiable by command. This is a local-ledger search, not proof about remote machines. The older checkpoint records the last installed proof and release gates; its former supervisor was abandoned. No build, browser test, watcher or publication was started by this audit.

The local source tree has newer mtimes than that checkpoint: Block's retained-plan.rs at 2026-12-30 21:32 UTC, Block Cargo manifests and locks through 2026-12-31 14:48; Puzzle 2D/3D/5D fill and brush Rust files at 08:03–08:05 UTC and a Puzzle3D editor manifest at 15:50. These mtimes identify changes to inspect, not content-digest or completeness evidence. A fresh sealed source capture and current receipt-bound builds are required.

The installed /Users/ueli/Documents/blocks.semio-tech.com/.semio-site.json still hashes to 44f51827c0fa402ede5baa99e4e4b5fbbfe20c8a4ff7be0e6afd4b970f2e3b1d. The old F8 stage at /private/tmp/claude-501/s/068211072079/scratchpad/site-f8/.semio-site.json still hashes to e7ac1cc00cbf4013d60602ab2844d614081a3e45cdca85514f4294b62119e56b. These are receipt-byte checks only, not a file-roster rehash or fresh mounted acceptance.

The current verifier stages a fresh Block candidate under this ticket's 🗑️generated/s-<first 10 hex of SHA-256 of run name>. It binds the linked Block guest and exact browser roster, requires Puzzle2D/3D/5D artifacts from the same Puzzle guest and their handoff digests, executes the mounted browser and stack checks, rechecks identities, then passes the pinned installed destination digest to the publisher's guarded promotion. The old F8 proof is not evidence that these gates passed for current source.

At the 16:06:57 UTC capacity sample, disk was soft with 21,337,522,176 bytes free; evaluation headroom was -1,853 MB, available memory 2,872 MB, swap-out 358.6 MB/s, and the enforcing warden reported swap churn. A 1,792 MB stage:catalog request was waiting; 3,584 MB Cargo was also queued. This fluctuating host sample is not an admission guarantee. The supervisor waits for a fresh sample with at least 1,792 MB headroom and disk below hard before invoking managed capacity, but that preliminary threshold is not a grant and cannot override the hard estimator or swap gate. Let the existing supervisor and normal managed gate decide; do not lower or bypass memory accounting. Prior fleet readiness was stale or disabled; this audit did not establish a viable current exact-source remote executor.

Repository tooling friction: rg is not registered with repo tools exec; an ordinary Python wrapper requested 1,024 MB and waited under pressure, so it was cancelled before work. Ticket and ledger inspection used read-only local file access, and no existing worker or capacity request was changed.

## Fleet recheck at 16:08–16:10 UTC

The active replacement supervisor is managed run 20261231T160447651Z-47297-9r8rhl, session 44527, waiting on pressure. The coordinator reports the receipt-pinned loopback preview on port 49987 served all three entrypoints HTTP 200; this is the prior installed proof, not a fresh release.

Read-only fleet host and worker queries show no currently demonstrated alternate full release executor. The sole host marked free, g1-m01, has a silent readiness role with a 1,254,159-second-old record and a replica-catching-up refusal; its live mesh status reports hard disk pressure, 14,039,404,544 bytes free and 24 futile cleanup passes. Thus the host-free aggregate is not an admission or source-readiness guarantee. g1-m12 is receive-only, with silent readiness, tools/cargo/run withheld and unreported awake state; other live hosts report headroom, pressure, CPU, disk, or load refusal. g1-m17 and g1-m22 were receive-only in the fleet finding and had execution headroom false. Readiness reports often serve a previous implementation, which alone cannot establish current exact-source closure. Fleet why-not-ready returned exit 2, unable to read the fleet store. Mesh reach succeeded to m01/m12/m17/m22, but reach is not a request-specific capacity or matching snapshot grant.

The current supervisor explicitly sets SEMIO_OFFLOAD=never and owns the sequence; the examined fleet read-only interfaces did not establish a safe, exact-source full Block/Puzzle release reservation. No alternative producer, reservation, fleet state change, cleanup, or readiness override was attempted. Continue the single existing managed supervisor; reassess only when fresh readiness, replica and per-request admission all permit the exact source cut.

## Fleet recheck 16:43 UTC

The fleet host sample newly marks g1-m22 free with headroom true and a fresh sealed readiness record, but also marks it receive-only/unsealed (3 seconds old), its execution state busy and its recorded frozen Cargo preflight fault cites unresolved cargo-grant peaks. This does not establish a current exact-source release runner. g1-m17 has sealed readiness but a 230-second-old host report, two running tasks and receive-only finding. g1-m01 and g1-m12 are free in the aggregate yet their readiness is silent (records approximately 1,256,195 and 812,868 seconds old); m12 is receive-only. Other fresh executors report headroom refusal. These are point-in-time reports, not a reservation.

Local capacity evaluation headroom -1,484 MB, disk soft, 2,911 MB available; Cargo request PID 93512 waits for 1,872 MB, short 3,356 MB. Local managed run inventory after 16:00 has no completed fresh Block/Puzzle Rust check identified; old caches and unrelated successful JS runs cannot attest the current cut. Existing supervisor remains 20261231T160447651Z-47297-9r8rhl, terminal session 44527. No new producer, reservation or fleet mutation was started.

## Fleet recheck 17:20 UTC

No exact-source eligible release or native-test worker was established. Host status marked g1-m01, g1-m12 and g1-m22 free, but readiness for m01 was silent for 1,258,476 seconds and refused with 13 replica events outstanding; m12 was silent for 815,149 seconds, with tools, cargo and run withheld and receive-only finding. m22 reported host headroom, but was receive-only/unsealed and withheld cargo after frozen preflight reported unresolved cargo-grant peaks; its sealed implementation matches its own replica, not evidence that the replica matches the requested source. Other live hosts had execution headroom refusals or were offline/stale. `repo fleet why-not-ready` exited 2 because the fleet store could not be read. These are point-in-time observations, not reservations. No task, build, reservation, cleanup or fleet mutation was started.


### 18:13 UTC fleet and capacity recheck

Fleet reports g1-m17 and g1-m22 idle with fresh readiness and no withheld capabilities, but both retain receive-only/unsealed findings; g1-m22 also retains its Cargo preflight fault. Mesh status reports m17 resynced without an exact-current-graph proof, while m22 reports rebaseline required and not resynced. Neither is established as an eligible release worker. g1-m01 and g1-m12 remain silent. Local capacity has eight live interactive-service grants in the shared session and no idle grants; no grant is demonstrably an orphan solely belonging to this ticket. Stage catalog PID 42271 remains waiting. The local sealed implementation reports 23 drifted files. No process or build was started or stopped.

### 18:26 UTC shared source repair

The repository limits gate identified two missing declaration-view job modules in run 20261231T182403300Z-95267-q27ygk. Fleet peers g1-m11 and g1-m18 supplied matching copies of both modules and the exact local importing file. Restored both files using verified SHA-256 and exclusive creation, without modifying the importer. Other queried peers lacked the files or refused the read.

Both peer-held declaration-view test inputs were also restored, using the same two-source check. The history package's locked dev-dependency on leb128 was repaired without changing other lock entries. Targeted repo limits passed with zero hard findings in 20261231T182943003Z-15943-84k6ho. The history crate is near the compilation source limit. The current release supervisor remains pending with memory below admission and the previous Pages artifact served all Block routes successfully at 18:23 UTC.


### 18:38 UTC recheck

No verified exact-current-source release worker: g1-m17 now refuses execution for headroom and remains receive-only/unsealed. g1-m22 remains receive-only/unsealed with the unresolved peaks Cargo preflight fault; its execution became busy during the query. Newly host-free g1-m03 also shows receive-only/unsealed and an execution headroom refusal. Host-free alone does not establish graph identity. The local stage catalog PID 42271 remains waiting and the warden reports danger/hold with swap churn. Existing supervisor was left untouched. The Block5D localized parser, Rust test, neutral fixture and TypeScript test are present in the shared tree.


### 19:39 UTC fleet and carried-source audit

The m14 readiness record is sealed and says ready, but the coordinator’s actual exact-worker graph action was refused by its manual hub drain until January 5 for unsaved caches; it remains in force. The latest host-free list is m01, m12 and m22. m12 and m22 have receive-only/unsealed findings; m22’s native preflight still reports unresolved cargo-grant peaks; m01’s prior readiness was silent. A host-free row or nominal readiness is not operation admission. The any-worker graph request is pending. No new build, reservation, drain removal or worker mutation was made in this audit.

The declared `cargo carried` operation captures a source manifest containing file SHA-256 and sizes and checks each restored file on the worker, then executes a locked Cargo action. Fleet artifacts are uploaded by content digest and downloaded with length and SHA-256 checks before rename. Its `plugin-describe` option specifically returns `<package>/descriptor.semio` and `<package>/descriptor.json`, not the component wasm or a Pages guest receipt; the locally consumed Block receipt and browser-stage provenance are not established by that output. The existing candidate builder explicitly disables offload and binds its browser stage to the `.cache/b/p/m/browser/release/modules/🧱️block/🧾️receipt.json` guest receipt. A verified bridge from a carried build into that receipt and promotion contract is still missing, as is a freshly authorized exact-source executor.


## Fleet admission at 19:38 UTC

The authenticated g1-m14 graph request 20261231T193754026Z-30765-418kbc was declined by the manual hub drain through January 5 for unsaved cache folders. The any-worker graph request 20261231T193837950Z-48717-tw0v2g was declined because every eligible worker fell below the default 6,144 MB headroom. The strongest observed eligible headroom was 5,742 MB. The direct carried plugin-describe route currently returns the descriptor files without the component/site receipt, so it remains insufficient for Pages promotion. The local release supervisor and the installed preview remain separate and active.


### Missing native module recheck

The staged-custody membership test and its JSON fixture are now present locally. Three missing renderer modules are present on authenticated peer g1-m21: `🎞️media-transfer/📂️natural-source.rs` (SHA-256 `58b483f0f94b7d8ded71c3775216bbad9302b98186e39a81dd05e1fe9fb72fde`), `🎞️media-transfer/🖼️original-media.rs` (`12e9ae5b9d88d74e41559f917e229583e121dc2a020181701169ebd9d872fcb4`), and Shell doc-open `🎨️theme-file-import-and-accessibility/📂️file-pickers.rs` (`e3061ab8eb12f8fc1c121fa4723dcf2b613fb79e295d2dc2574abaa284eff12e`). Both live declaring/split owner files match m21 byte-for-byte; m11 and m18 omit these new files. The peer read is `repo fleet mesh call g1-m21 read --input` with a JSON `paths` array; it supplies base64 and SHA-256. Root owns exclusive restoration. No source was changed in this audit.


### Missing solid-cut import

The local `🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🔪️solid-cut/🧩️placed/🟦️.ts` imports an absent `box-difference.ts`. Its SHA-256 `f2f43df0417d29483e7d9cc34f156b9ed1a8612d8ca3cee5d40ec182f36fcc79` matches the importers on enrolled peers m21 and m11. The peer target contents differ: m21 has 10,061 bytes SHA-256 `e3a86ad94b079670ddb4e098a7dff492573d539b5a4f8c84b068ebeb5b2beb13`; m11 has 9,596 bytes SHA-256 `79b7780ad5e41a803cabc0bb34740a93a0f953350eebebef1c32aa301b6471da`. m18 has no copy. Their recent differing versions do not establish which is authoritative despite matching importers; no source recovery was made.


### 19:46 UTC shared renderer source recovery

Three modules present on the enrolled g1-m21 peer were absent locally. The media-transfer crate declaration, shell-surfaces declaration, and document-open split owner all matched the local bytes before restoration. Each payload's byte extent and SHA-256 matched the independently inspected peer record. Exclusive hard-link publication created only the three absent source paths in 20261231T194618649Z-21680-oweido. No declaring module was overwritten.

- 📂️natural-source.rs · 9,147 bytes · 58b483f0f94b7d8ded71c3775216bbad9302b98186e39a81dd05e1fe9fb72fde
- 🖼️original-media.rs · 10,182 bytes · 12e9ae5b9d88d74e41559f917e229583e121dc2a020181701169ebd9d872fcb4
- 📂️file-pickers.rs · 23,207 bytes · e3061ab8eb12f8fc1c121fa4723dcf2b613fb79e295d2dc2574abaa284eff12e

The six files, including all three owners, passed Rust parsing in 20261231T194653331Z-36077-iafzss. The scoped limits check passed with zero hard findings across two compile units. The previously missing native staged custody test and its JSON fixture also exist locally through the owner's completed batch. Native renderer compilation remains required.

Peer follow-up: m21’s 19:50:09.575 UTC version is approximately 95.5 seconds newer than m11’s and adds bounds validation of position and edge-position arrays against the stock box. A new m21-only `native-box.test.ts` (SHA-256 `2871fcd3fca34a8b7389ac05ec02396322b6b14b03208bef26601ef704e4e86f`) was modified at 19:50:13.353, alongside `native-box.json`; m11 lacks both. m17, m22, m15, m03 and m18 omit the target. These observations indicate a recent m21 implementation but do not establish its author or an authoritative final source cut. No copy or merge was performed.


### 19:54 UTC solid-cut source recovery

A wider document host test exposed another missing renderer module, box-difference.ts. The old g1-m11 and newer g1-m21 versions shared the exact local importer and differed only in four hunks adding stock-axis bounds checks and passing the stock size to the existing validator. The newer enrolled peer also held the companion fixture and native-box tests from the same implementation. Restored that coherent, more complete batch in 20261231T195351823Z-10172-1s44kw without rewriting an existing path. The restored component SHA-256 is e3a86ad94b079670ddb4e098a7dff492573d539b5a4f8c84b068ebeb5b2beb13. The full document host outcome and native-box test invocation exited successfully as 20261231T195420078Z-21778-h9qnhg.


### 20:04 UTC capacity recheck

The repository-managed cleanup completed successfully. Its cache-prune stage found zero eligible build units or ended test runs to remove. The supervised Pages release is still alive and refused fresh work on the latest samples for insufficient memory headroom and the existing disk soft limit. The earlier preview process is still alive. No manual mounts, caches or foreign processes were changed.

## 20:14 UTC release and shared source recheck

The existing Pages receipt 44f51827c0fa402ede5baa99e4e4b5fbbfe20c8a4ff7be0e6afd4b970f2e3b1d remained exact and all three Block routes returned HTTP 200 in 20261231T200416894Z-78586-lgr987. The fresh supervisor continues to wait for 1792 MB of available headroom and writable disk. Managed clean exited successfully without pruning build units. The new fleet graph attempt 20261231T201414157Z-51969-75shij found no worker with its required 6144 MB headroom. The leaked-process collector ran in dry-run only. Its positive candidates were capacity-door waiters deemed superseded by age and no grant, and did not provide reliable evidence of abandoned work.

A broader browser suite exposed four missing source modules under the browser Store readable component. Authenticated g1-m15 returned their exact bytes against matching SHA-256 fingerprints of the existing declaring modules. The first pair was linked only into absent paths in 20261231T201335682Z-33915-goe711. A follow-up recursively collected the remaining same-directory dependency closure in 20261231T201435566Z-61271-lj5ipf. No existing source was overwritten.

The recovered streaming deflate module also required the existing SPR history checksum's incremental export. The sole missing hunk from the authenticated peer was merged after checking that it made the complete caller SHA-256 exactly 9bc00bb381ea9b9cd6ccd82d4c3693a0de3bdfc315066938cbbd2eece92fa025 in 20261231T201551721Z-96138-wu9l28. The combined browser import, normalized preview, OBJ companion, readable Store, signed custody and host-outcome suites passed 68 tests across 11 files with 409 assertions in 20261231T201603353Z-1774-3x3n6y. This validates the restored source import chain and the picker changes. The installed Pages candidate predates these fixes.


### 20:24 UTC fleet recheck

No newly demonstrated exact-source release worker. Host-free m12 and m22 remain unsealed/receive-only; m22 reports three running jobs and m01 has no execution status. `fleet why-not-ready` could not read the fleet store. Existing supervisor run 20261231T160447651Z-47297-9r8rhl remains running. No build, worker mutation or duplicate supervisor was started.

The 20:24 browser regression sweep found two additional shared-source gaps. The exact g1-m21 replicas of the background-fault helper and solid-cut exact-progress helper were restored into absent paths only in 20261231T202509832Z-52338-8x18ye and 20261231T202554962Z-71012-6myp2w. Their declaring source matched the live working tree before each restore. The document-load effect was updated to import the helper from its current source directly, like the other renderer callers.

The synchronized signed-picker and renderer regression suite passed 87 tests in 20261231T202753089Z-590-j3zzse. The exact installed receipt and all three served route HTML digests were revalidated in 20261231T202740647Z-99471-482usf. A fresh Pages candidate still awaits admission.


### 20:37 UTC fleet recheck

No verified exact-source release or native contender emerged. Host-free m01 has readiness operator-disabled; m12 has a silent readiness loop and receive-only/unsealed finding. m22 is no longer host-free, remains unsealed and has the unresolved cargo-grant peaks preflight. m14 retains the previously reported manual hub drain. The existing supervisor run 20261231T160447651Z-47297-9r8rhl remains running. No graph, build or worker mutation was initiated.

The browser suite on the current source passed after restoring the safe-area measurement helper. Authenticated g1-m21 supplied SHA-256 d7b01748563bf03280dd170def91af4e1300557c6bc8ecb5aa2e9bf7271ee6c2 with an identical declaring file. Recovery was limited to the absent path in 20261231T204130077Z-62487-g26c95. Local capacity at 20:37 remained below the release grant with seven running grants, ten waiters, and disk in its soft state.

The installed receipt passed a mounted Block3D GLB import and exact BRep export in 20261231T204403797Z-73689-iy2ee0. The installed raw picker is hidden in Block3D and unregistered in Block5D, confirmed by its descriptor and Chrome command-palette probe 20261231T204304840Z-69399-vmoajw. The fresh verifier refuses it at the raw-picker gate in 20261231T204536796Z-80743-zq2spo. Live source declares both on eligible mounted signed actors. Fresh native and mounted verification remain required.


### Smaller native fleet route recheck

No verified exact-source smaller native route was established. m02, m18 and m21 report serving a seal matching their own replica with no capability withheld, but this is not a match to the current source cut or an operation grant. The worker report was incomplete and `why-not-ready` could not read the fleet store; m21 recently cancelled a managed build under swap pressure. Carried Cargo offers a source-manifest route in principle, but current source capture, admission and cache availability were not established. Existing local native and release supervisors remain untouched; no duplicate test was submitted.

Promotion now checks the current 3D and 5D raw picker source hashes against the compiled guest’s authenticated source manifest before and after the mounted tests. This is scoped to the picker declarations, producers, guest and reactor owners, and WIT boundaries. Six neutral cases and the earlier installed receipt passed in 20261231T205437111Z-21110-ek1wmo. The installed manifest is internally valid and the earlier guest is refused by the current picker source check. Release supervisor 44527 and retained native test 27020 remained live at 20:54 UTC. Headroom was negative.

Restored four missing SPR deflate modules into absent paths from authenticated g1-m15 capture 20261231T205608354Z-27903-qvl7my. The saved caller fingerprint matched the current caller. A newer peer recapture did not match and was not applied. The exclusive restore passed in 20261231T205816100Z-37108-ok3jxv, followed by Rust syntax checks and the history limits gate in 20261231T205835546Z-38560-kmfexz and 20261231T205842242Z-39067-lbbx2u. The latest browser suite passed 91 tests in 20261231T205533632Z-25316-r42kgt.
