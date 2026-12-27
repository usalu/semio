# Process production readiness

## Release scope

The site checkout is [process.semio-tech.com](/Users/ueli/Documents/process.semio-tech.com). Its initial working tree was clean. Its existing release serves the Process Hub composition and the concrete, metal, robotic, and wood extensions from the same origin. The checkout already owns its custom domain, GitHub Pages marker, README, and license.

The current Process browser entry accepts the explicit `process3d` variant. The corresponding release target is `repo run @semio-tech/framework-os-dev:build-process3d-react-release --configuration=release`. It publishes to `.cache/b/p/m/vite/release/3cba2831eaad8f2e/out`. The release copy needs the Pages domain and root files, the validated output for the current source, and browser smoke results from that output.

## Existing workflow coverage

The plugin simulates subtractive and additive measures through the B-rep kernel. The two-peer browser journey covers opening the timber example, resetting stock, presenting piece selections, authoring concurrent split-branch cuts, Hub convergence, a short outage, and continued editing after reconnection. That journey exercises staged saw cuts. Keyboard operation and other measure families need their own evidence.

The July end-to-end ticket records a prior sealed Firefox run of 19 scenarios and three World chains, alongside 496 native macOS cases. Those results apply to the earlier source cut.

## Build infrastructure

The current graph query reported that the checkout had no sealed project graph. Registered read-only Git operations provided source inspection while the release build requested the graph. The fleet status reported delayed readers and roughly 18 GiB of free disk space against its 22.8 GiB floor at the start of the work.

The remote graph query was refused because the pinned worker was absent and no worker was eligible. The local release run entered file inventory admission after the planner obtained a smaller memory grant. The lease-aware, host-only cache collection preview found little reclaimable space in its bounded scan.

The MCP deadline cancelled the first release attempt at 300 seconds. The release was restarted through the repository CLI, which avoids the MCP timeout.

## Static baseline

The existing Pages checkout passed the Chromium smoke test in English and German. Each run checked the document language, completion of the default Demo load, the Workpiece panel, and switching from Editor to Viewer and back. The two Demo loads completed in 8.2 and 7.2 seconds with no observed browser or same-origin HTTP errors.

The keyboard check also passed in both languages once the harness waited for both role buttons to be enabled. The initial failure sent Enter to the page body because the next button was still disabled during the transition. The keyboard run observed 84 local requests and 88,799,819 transferred bytes by Demo load in each fresh context. The Workshop tests install all four material extensions and use their machine contributions, so removing those loads requires separate compatibility evidence.

A 390 × 844 Chromium mobile viewport also loaded Demo and exposed Workpiece with no observed errors. This verifies the narrow layout in Chromium.

The separate filesystem check verified eight local HTML references and all 15 packed cores against their per-core indexes, shard sizes, gzip checksums, and WebAssembly magic. The distinct shard files occupy 75,017,651 bytes.

The largest decoded core is 335,703,406 bytes. The working tree includes a gzip producer and corresponding browser loader. The release still needs a measured check that this variant uses the producer and that every resulting file fits its publication limit. The existing site totals 98,744,153 published bytes. [GitHub large-file limits](https://docs.github.com/en/repositories/working-with-files/managing-large-files/about-large-files-on-github), [GitHub Pages limits](https://docs.github.com/en/pages/getting-started-with-github-pages/github-pages-limits).

## Changes and evidence

- [Engagement vocabulary and hint](engagement-localization.md)
- [Replay cursor boundaries](cursor-boundary.md)
- [Imported GLB in the read-only viewer](preview-viewer.md)
- [Keyboard trace](role-keyboard-audit.md)
- [Process gzip delivery](packed-core.md)

The Lodash oracle passed all 13 command cases and four cursor cases independently. The glTF Transform and Three.js preview oracle passed. Rustfmt parsed the three focused Rust modules. The first combined Cargo regression run did not reach the test binary because its compiler tool query timed out after 300 seconds without a memory grant. A retry fetched the missing dependencies and began compiling after the planner exited.

The focused Vite delivery fixture stages 13 files and verifies gzip encoding, factory rewriting, zlib decoding, and WebAssembly execution. It passed, as did both gzip/shard tests. The older aggregate Nx cache check still fails independently at its snapshot authority step.

## Renderer release blocker

The local release plan exited 75 after discovering a missing Hub actor module in ShellHost. Three production paths import it. An independent scan found that all three unresolved local imports reference the same module. The failure occurs in the source snapshot and the live checkout.

The missing module was reconstructed against the recovered owned schema and current handle contract. The seven distinct Vitest cases passed in the live test file and two captured copies. They cover commit, rollback, failure and instance ID reuse. The release target was restarted from the recovered working tree.

The rerun crossed the previous missing-module failure point. Scans of 629 renderer and Process entry sources and 217 catalog, distribution, and composition sources found no other missing explicit relative imports in those scopes.

A separate release-profile playground run staged five plugins and built the release canvas fonts. It waited more than five minutes for memory before compiling the boot components. That secondary run was cancelled after the host reported critical memory pressure, and the release target continued.

The local typecheck also requested a separate graph worker during the pressure period and was cancelled to preserve the release plan. Two later remote graph probes reached workers that the host report listed as free, but both were refused because their scheduler status was unavailable.

The second release plan reached several hundred projects, then reduced its scope after the worker exceeded its memory grant. The replacement worker exited before sending readiness. The host log recorded `Captured Source contents directory required` with no directory in the worker environment. The direct release-profile playground route was restarted to resume from the staged tooling and font artifacts while that handoff is investigated.

The closure reader now publishes and leases its captured source and passes the content directory to the Node worker while preserving the original digest handshake. Both focused controller cases passed. The release retry waited four minutes for a graph worker and was cancelled during that wait to prioritize the active native build and Rust regressions. Real worker validation remains pending.

The live two-human contract suite passed 29 tests across eight files. It covers receipt and witness validation, staging, cancellation, and hub order permutations for concurrent edits and short reconnects against a fast-json-patch oracle. Live two-browser convergence still needs a fresh build.

The active release-profile playground advanced to building the plugin descriptor. A second lease-aware host cache collection completed when free disk space fell below the hard watermark. The graph partition measured 5.93 of 6 GiB and its focused collection preview found no eligible entries in the selected areas. A documented owner-only dry run still queues for graph service memory.

The full local Process Bun suite passed 37 tests across 16 files, with 2,306 assertions, including SQLite archive layouts and rich round trips. The distribution entry requires the owning target to supply its generated catalog, staged engines and native invocation. The playground release profile builds an interactive dev service, so deployment still requires the production target.

The fleet also refused a production run on g1-m14 because its scheduler status was unavailable. The local graph service remained on the earlier sealed implementation. After its request queue drained, the service was stopped cleanly, and the repository promotion succeeded. The capacity report found no source drift from the new sealed tree. The production target restarted as run 20261226T225323051Z-2917-tw47gg.

The promoted graph service started after cancelling the secondary playground compile and releasing its memory. It queued the production graph slice for a minimum 2,350 MB grant. The playground had compiled through store history dependencies of the plugin descriptor. No interactive service had begun listening.

The Pages staging helper consumes the production owner's receipt, copies only its release files, carries through the Pages configuration, supplies the existing 404 fallback convention, and leaves the checkout untouched during validation. Its synthetic staging and compressed-core check passed. The helper also rejected an actual receipt for a different product.

A streaming section inventory of the shipped 335,703,406-byte core measured 305,494,328 bytes of WebAssembly code, 28,116,783 bytes of data, and a single 92-byte custom producers section. Stripping custom metadata would have negligible effect on browser download or compilation. The five primary gzip cores account for almost the entire 75 MB of compressed core payload; the Process core alone is 48,640,615 compressed bytes.

The sealed production rerun reached actual planning and exited 3 at required graph publication headroom, reference 43ebf829. The graph image had 47,136,768 free bytes against 1,073,741,824 required, with zero optional files retired by the preflight. It holds 3,813,363,712 allocated bytes under selected and 2,558,361,600 under inference, all written by recent work. The targeted graph and CAS collection previews found no eligible entries. The old owner-only reset would invalidate graph authority and preserve this derived storage. The local graph service drained and was stopped while the retirement contract is investigated. The release-profile playground resumed as a parallel route to fresh interaction evidence.

The established WASM materializer applies full size optimization up to 134,217,728 bytes and only stripping above that threshold. The Process core is beyond the threshold, and the build already shares generics. A larger whole-core optimization has no established verified memory or compatibility result on this checkout.

The read-only viewer now supplies transformed imported model bounds to the existing World Auto Fit control. The previous default camera could leave distant or oversized stock offscreen. The shared fixture covers translated and rotated vertices and distant stock. Three.js independently checked that the renderer fit projects these cases inside the viewport at aspect ratios 0.5, 1, and 2. [Imported viewer camera evidence](imported-camera.md).

The live 37-test Process Bun suite passed again after adding imported-model fit. Scene still uses its fixed near and far clipping planes, which can clip geometry at extreme scales. The direct playground retry queued for over six minutes during generated input staging, then was cancelled to prioritize the production retry once the graph retirement patch was ready.

Required graph publication now has a pressure-only retirement pass for inactive inference checkpoints. The pass uses the existing image custody and selection writer, protects live requests and pinned scopes, bounds its work, and rechecks physical free space after retirement. The seven focused tests passed with 90 assertions and independent Python and SQLite validation. The updated implementation was promoted successfully. Production run 20261226T231938380Z-52251-gjxfpa is the first real use of the repair.

The queue-only run was cancelled when the inspection found dead optional pins with a six-hour grace period. The current retention contract applies those pins to the separate owner-pack namespace. The progress store already allows volume-pressure retirement of inactive siblings. The final patch follows that distinction, preserves live and uncertain holders and the separate owner packs, and passed eight focused tests with 96 assertions. The revised implementation was promoted. Production run 20261226T232356756Z-60359-qlnmc8 is active. The fleet refused the later g1-m21 probe because its scheduler status was unavailable. [Graph checkpoint recovery](graph-headroom-checkpoints.md).

The live release verified the disk repair. It crossed the publication gate and reached owner scanning, with 46,963 source observations and 9,728 memo rows at the first check. The graph partition measured 2,580,324,352 bytes free, up from 47,136,768 at the prior refusal, while the new active checkpoint scope remained. Fleet blocker g1-m03-421 was resolved.

The live native run 20261226T222134742Z-34720-igtars passed both exact Rust tests: localized engagement commands and the follow-all cursor boundary. Its cold test-profile build finished in 76 minutes 52 seconds. The final link peaked at 4,316 MB and reported the repository's 4,096 MB budget warning. The viewer framing and rendered-language hint Rust tests still require a separate native run.

The full production run continued through more than 330 graph project entries, then exited 3 at minimal-slice memory admission, reference d8a08080. The worker measured 6,104 MB and the broker could grant up to 5,721 MB for that run. It had kept scanning after optional checkpoint writes hit their disk reserve. This was reported as blocker g1-m03-426.

The owner-only retry 20261227T001804438Z-61254-0e99y8 exited at graph headroom, reference 6f6f7b33, with 319,111,168 bytes free. Its progress holder still named the live resident graph host from the ended full plan. The idle service reported zero requests and was stopped through its supported interface. The next owner-only release run 20261227T001911574Z-62895-k2d9e9 began with a fresh source capture.

The owner-only retry crossed storage admission after restarting the idle graph service and admitted 136 owners. It exited 3 when the repo build owner could not resolve the declared build-ci-definitions test route, reference 21d712b0. This was reported as blocker g1-m03-427. Cache inspection found a Process session receipt and browser support, with the five browser component materializations still missing. The direct release-profile playground uses the same component modules root. Its generated-input stage was admitted immediately after stopping the idle graph service at 00:27 UTC.

The repo build manifest now supplies the missing build-ci-definitions leaf and its aggregate dependency. The focused test reproduced the exact missing-route failure before the repair. The canonical declaration and independent SQLite route checks passed afterwards. The next production run still needs to confirm live owner inference. [Aggregate route repair](aggregate-ci-route.md). The component staging run verified the pinned browser WASM tools and began its generated Rust schema preparation.

Live repo commands briefly hit a mixed-version process identity import. The shared source subsequently updated the termination entry to use the current identity API. The live modules imported and the macOS boot session read succeeded in 20261227T011651389Z-84326-7awbzk. Blocker g1-m03-436 was resolved. The fleet probe then reached replica admission, which refused the stale cut and reported a newer capacity ledger than the installed executable reads. The already-admitted component compiler continues on its captured implementation and compiled the OS kernel and plugin interpreter imports.

## Static deployment acceptance and checkout update

The absolute Pages checkout is `/Users/ueli/Documents/process.semio-tech.com`. It keeps its existing Git metadata and site configuration. The receipt-backed staging script builds a reviewable scratch site. The publish script installs only its generated top-level entries and retains a backup of the preceding generated release until the resulting site passes verification. During an install error it rolls back completed moves. A synthetic check passed rollback after a symlink refusal, refusal to overwrite an unrelated file, successful replacement, retirement of an obsolete packed-core index, and preservation of the Pages metadata and shared files (run `20261227T021051879Z-35153-p9oort`). The real checkout has not been edited.

## Host diagnostics while compiling the browser components

At 02:10 UTC `repo doctor --language=en` observed the active Process staging child holding the native dependency image and saw other legitimate requests queued behind it. The disk warden had reported 25 earlier cleanup failures. Its log shows that automatic GC refused to write underneath an unattached lease partition. A later cache status showed that partition mounted. The explicit supported host-only, offline, scoped-by-time dry run `20261227T021134705Z-37039-r0lo76` completed and identified only 24 KiB of eligible reclaim. No automatic reclamation was counted in the release plan. The native compiler stage continued on its admitted grant and remote leaf workers.

## Shared live source and active native build cut

At 02:13 UTC, inspection found that the active owned native capture includes the tested Viewer GLB and camera changes, editor engagement hint, and cursor boundary behavior. The live counterpart lacked several of those changes even though the capture remained intact. The replica regression was recorded as `g1-m03-453`. The two original owners are restoring unique hunks in the shared files, accounting for newer site-aware WebAssembly delivery changes and preserving the other developers' edits.

The browser playground capture and canonical static target have separate invocation authority. The repo CLI supports retrying a target with its own exact retained snapshot. Neither a playground capture path nor its digest establishes identity for the static target. The Process release playground source-cut flag is constrained to prototype in the owner schema. The static release must assemble and validate prerequisites under the official target, which can accept any legitimately matching artifacts already staged.

## Deeper baseline browser diagnostics

Run `20261227T021602211Z-45913-5itv2w` repeated Chromium EN and DE desktop and EN mobile smoke. A separate inspection after an immediate switch from Editor to Viewer and back found the installed English build's extension status explicitly failed at 3 of 6, with a Retry action and no page or local HTTP error. Its previous shipped controller distinguishes failure and cancellation. The baseline runtime's loaded indicator and role toggle success alone therefore do not establish extension health. The browser probe now supports inspecting intermediate console and request failures, waiting for the extension progress to settle, and requiring absence of an explicit extension failure. Turn on the latter with `PROCESS_SMOKE_VERIFY_EXTENSIONS=1`.

Without switching, German desktop and English mobile settled without the extension failure while English desktop ran out its 60-second readiness check amid host contention in `20261227T021830741Z-50767-elhexn`. This is a baseline-only, partial reproduction. Do not equate it with a failing fresh cut or a proven root cause. The shipped code differs from the current contribution publisher. Recorded as `g1-m03-455` pending verification on the new static candidate.

## Integrity follow-up and current-source verification

The shared engagement/cursor and viewer fixes have been restored. The restored static Vite path uses the live site-aware gzip policy. The focused gzip/publishing tests passed six cases and the GLB geometry oracle passed again. The closure worker test was updated to its live owned source-publication path and passed 16 assertions. Pressure-only reclaim was safely ported to the new holder and filesystem identity validation, with eight focused tests and a separate custody test passing.

The current renderer contribution publisher could return a failure or success after receiver retirement. A focused reproduction and repair distinguished retirement for the started crossing, the same-pack waiter and the changed-pack queue. A genuine installation failure retains its reason. Three focused cases and an independent async queue model passed. This race is established in the current code. It does not identify the cause of the earlier shipped Pages build's extension failure.

The 02:29 UTC Process Bun run on the newer shared source passed 31 cases and failed during module loading because Hub credential-delivery imports an absent protected-bootstrap schema. The same owner references an absent native protected-bootstrap test fixture. The earlier 37-case pass remains isolated to its earlier source state. The missing exact inputs are tracked under `g1-m03-458`. Reproduction did not involve reading or changing credentials, and no replacement authorization contract was invented.

The official fleet gate listed two peer copies of both missing inputs. The g1-m11 copy matched the local TypeScript consumer, its tests and the native Rust decoder exactly by SHA-256. A different peer had a different source revision, which was left alone. Only the exact matching schema and synthetic fixture were restored. The current Process Bun suite then passed **37 tests and 2,306 assertions** in `20261227T023532757Z-87985-fjy4ff`. The focused credential delivery suite passed seven cases and 32 assertions in `20261227T023551308Z-88598-q82jqd`, including independent Ajv validation. The missing-input blocker was resolved.

## Repo generation and fleet dispatch

The latest fleet full-release retry `20261227T022248095Z-59205-hiq1ny` could not finish reading replica readiness and still reported the format-10 reader encountering capacity ledger format 11. The first-party foreground recovery `20261227T023453279Z-86347-ltup3k` reproduced the exact earlier promotion refusal before any compile or install. The retry loop on our own command was cancelled after seeing the cause. The separately running official fleet entry executable also reports a format-10 reader and accounts for newer rows as opaque holds. No writer rows, leases, or active peer executions were modified. This recovery catch-22 is tracked as `g1-m03-459`. The already-admitted native staging command continued using fleet leaf compilation.

## Workshop and contribution transport limits

The installed site's four public extension descriptors declare 90 entries in the Process machine topic. Their non-escaped JSON is approximately 2.04 MB total. The largest single entry per extension is 156,865 bytes concrete, 239,730 metal, 310,582 robotic and 205,960 wood. The live Process contribution command imposes a 49,152-byte wire limit and the current React path sends a complete single push. A whole-entry splitter cannot carry these measured entries. The baseline uses a different, earlier delivery owner.

An owned bulk delivery design needs transport fragments within the exact encoded envelope, confirmed progress, an atomic guest commit and safe cancellation. The current action path has no application acknowledgment or accessible per-instance draft owner for this payload. The natural-source ingress has authentic paged receipts, but the live Process and framework hooks provide document mutation authority and no atomic contribution-config commit at that boundary. The neutral wire fixture and feasibility audit are retained. The unconnected provisional code was removed. The current contribution transport boundary remains open as `g1-m03-462`.

The browser probe now checks named Workshop machines for all four English material groups when requested. An earlier diagnostic read directly observed Concrete, Metal and Robotic entries expand. One later old-site run failed its boot marker before reaching Workshop and remains diagnostic, not release evidence. When the application exposes a boot failure, the probe now records the visible error message in addition to the boot marker.

The official worker adoption mechanism accepts the group server's fitting green release under its signature, smoke, contract and withdrawal checks. The attached fleet store's newest visible macOS arm64 green receipt was dated December 22. Locally retained CLI generations were dated December 20–23. No current fitting reader was identified or activated. The live checkout's foreground installer remains unable to promote through the older reader. The possibility of a later authorized group-server green release is independent of the active native build.

The active installed generation's receipt and binary match and declare reader 11; running its capacity status reads the live holds. The separately staged native replica binary and the current live TypeScript promoter use reader 10. Calling the exact installed repo binary still delegates promotion to that TypeScript gate and full fleet admission additionally rejects the stale local cut (`20261227T025439393Z-28731-prozww`). Local replica status reports a healthy daemon process but incomplete tree verification and stale-base holds. No confirmations of pending deletions were made. The release fallback remains the already-admitted native component scheduler.

The live shell now displays a localized contribution failure from the shared primary and spawned session path only while its captured receiver is still current. The focused notice, retirement and pending empty-pack tests passed five cases and 18 assertions; an independent Lodash locale oracle matched all cases. Typed display-safe guest details are shown when available and raw failure diagnostics stay in logs. Browser integration on fresh source remains pending.

## Remaining static build preflight

The catalog publication target is `repo run @semio-tech/s-dev-composition:generate`. Its publication manifest selects `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated`; the static preparation reads the absolute root from `SEMIO_PLUGIN_CATALOG` and requires its `🎠️playgrounds.json`. The current generated directory contains that projection and the dedicated catalog `🧾️receipt.json`; its inputs should be revalidated or regenerated for the production invocation. A catalog receipt is distinct from the final static site's `.semio-artifact.json`.

The native fallback is still processing the first of five components. At 03:13 UTC it was above 790 compiler units. Fleet status's aggregate remote concurrency is not a promise of eligible per-unit scheduling. A direct scheduler sample later showed no queued actions and one executing action, with half the registered workers reporting headroom. There is no supported adjustment for the already-admitted native invocation. No other session or shared service was interrupted.
