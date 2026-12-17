# XLSX Packaging Verification, December 15

`repo run @semio-tech/stdio-xlsx:build --skip-cache --skip-remote-cache --source=live` captured source digest `b0f933038dab` but failed before compilation in graph planning. The resident service reported repeated `HostCapacityRefused` failures, reference `5b1a0514`.

A local fallback build of `semio-hub-stdio-office-xlsx-prototype-component` for `wasm32-wasip2` was launched with one Cargo job. The initial attempt failed because the configured compiler wrapper requires the repository launcher; the second explicitly selected `rustc`, matching the ticket's existing native fallback. That attempt inherited a shared build directory from `.cargo/config.toml` and was stopped. The replacement explicitly isolated both Cargo build and target directories under ticket-generated `packaging-dec15`; session 16419 exited 143 while compiling dependencies, without a Rust diagnostic or output artifact. This fallback would not produce a sealed source-cut receipt and cannot by itself qualify a mounted browser journey.

## Diagnostic Shell Boot

Run `20261215T184655458Z-79289-alsqyw` has an empty `output.log`. The journey verdict reports only `original-turn.native-return-refused: authority (invalid-value)` during shell boot. The bridge constructs that message from a broad WIT refusal; the retained verdict contains no operation, component or stack, so it does not identify a cause. The same journey directory also contains older successful screenshots and workbook files that are not evidence for this run.

The shared full-S activation receipt is dated November 30, the Space component receipt November 26, and the Stdio and Office component receipts December 14. They span publication times. Their differently named hash fields cannot be equated without verifying the hash domain, and these observations do not prove which mismatch caused the refusal. Retest against the managed source-cut session and capture the full page error stack and failing component operation if the refusal recurs.

## Managed Launcher and Receipt Paths

The December 15 standalone resume progressed through descriptor emitter preparation, then failed Cargo source admission with `process.source.active-lines-exceeded`: `semio-s-artifact-stdio-xlsx-base` had 4015 active lines against the 4000 limit. It did not publish a fresh Office proof.

The fresh standalone command is `repo dev playground stdio-xlsx react prototype --source-cut`. Its prepared path builds renderer engines and descriptor emitter, browser support and the boot components, publishes fonts and the prepared activation, then serves from the retained overlay. A retained browser group is reusable only for the same retained XLSX cut and admitted emitter. Cut products are isolated under `.cache/b/p/m/c/<64-hex-digest>/browser/prototype/`; inspect `modules/💼️stdio-office/🧾️receipt.json` and `runtime/react/stdio-xlsx/activation/🔣️receipt.json` there.

The bare full-S command is `repo dev playground s react prototype`. Its live-source managed path rehashes the staged component receipt's declared inputs, selects missing or stale boot components, checks the activation artifacts and support digest, publishes activation if needed, and serves. It may reuse a current live-staged Office component; it cannot automatically use the isolated standalone cut's products. Full-S activation uses the healthy session subset, so confirm both `stdio` and `stdio-office` in `.cache/b/p/m/browser/prototype/runtime/react/s/activation/🔣️receipt.json` and current component source verdicts. A stable before/after census of receipt-declared sources helps bound concurrent changes but is not a sealed source-cut proof.

`repo dev playground s react prototype --source-cut` is the coherent full-S path; it captures the full selection but its prepared launch builds the boot closure and activates the healthy selected subset. The inspected code does not establish that Office is required in the S boot closure, so verify membership rather than assume this one command proves Office. The request schema permits an S retained digest only with the GIS component scope, not the standalone XLSX digest. The standalone proof followed by the bare managed S path therefore provides separate cut and integration evidence, but can duplicate compilation; direct full S avoids that work only if its actual completed activation includes current Office. `--serve-existing` is unsuitable to establish freshness.

The Office component receipt's `wasmSha256` names the original component, while the browser fetches generated core Wasm files. Record the actual network URL and hash the response bytes against the corresponding core file in the exact served module root. The activation `artifactSha256` uses the activation component digest, a different domain from the component Wasm hash; compare it using its own digest owner, not to `wasmSha256`.

## Shared Office Staging

`repo dev playground stdio-xlsx react prototype` without a source-cut option prepares the XLSX boot closure in the shared prototype module root. A narrower producer is `repo components iterate stdio-office`, with `repo components iterate stdio` for its base. The iterate producer uses the managed browser component driver and selected-mode publication. The parser also supports `repo components iterate stdio-office --source-snapshot <managed-checkout-root>`: a playground source cut is a checkout snapshot, and the component driver accepts a managed checkout directory after holding and verifying its snapshot receipt. Verify the printed snapshot digest against the standalone cut and the resulting live source verdict before S activation. This compiles the captured source again and does not transfer the cut's previously built Wasm; compiler-cache reuse is conditional. If live sources have moved, default full-S freshness will exclude the stale component.

After staging, use the bare full-S launcher and verify its activation receipt includes `stdio` and `stdio-office`; the full-S healthy-subset policy does not itself require Office. `components describe --facet browser --snapshot-root` is a separate command that writes committed semantic descriptor pairs, so it is not necessary for this staging route. No launcher option was found that promotes cut-scoped browser bytes directly into the shared root.

## Office Build Capacity Recovery

The active shared Office build's Cargo PID 52197 compiles `semio-hub-stdio-office-component` from `/Users/ueli/.lv/o/3f08/c/12580d03e486` with profile `prototype` and `wasm32-wasip2`, build lane `p5c44cc` and target `t-ce555540`. The lane metadata names the same Office crate and workspace key. At the observed wait it had 721 compiled units, none reused, and no staged component. The binary editor unit requested growth from 768 MB to 2622 MB; the sampled host had 1249 MB spare against the 1854 MB growth request.

`repo capacity run --memory=3072 --cpu=1 -- repo components iterate stdio-office --source-snapshot /Users/ueli/.lv/o/3f08/c/12580d03e486` is a supported candidate after the current run releases custody. Its driver uses the same component, source root and profile, and the same workspace/crate keyed pooled-lane mechanism. Failed component lanes are restart-held; pool selection, agent/session affinity, custody and compiler fingerprints still decide actual reuse. Neither the same lane nor reuse of the 721 units is guaranteed. The explicit capacity grant is passed to the child and informs compile sizing, but it must first be admitted above the host floor and other reservations, and unit growth can still queue independently. The observed data does not establish that cancellation and restart would be faster or that a 3072 MB admission would succeed. No cancellation was performed.

## Shared Office Published and Stdio Cache

The shared Office receipt now reports `wasmSha256` `199f8740bb8d4bb77a2070f82e567462d11ff7cc2cb890a2b7e20c1e1c6ffe48` and `sourceTreeDigest` `4cc67fe7d894d1a2fb2cb1c596ff34df60c8754d5e8993b822b06b31bc8f4d83`. The Stdio pass uses a separate lane `p9cfd2d`, whose metadata names `semio-hub-stdio-component`. At inspection it had compiled one unit and was waiting for growth on `proc_macro2`; an earlier build-script forecast was 3507 MB. A 3072 MB outer grant may be too small for that forecast and is not shown admissible by the sampled host capacity.

For a local-only managed retry, remove the inherited `SEMIO_UNIT_CACHE=off`, set `SEMIO_UNIT_CACHE_REMOTE=off` and `SEMIO_OFFLOAD=never`. The remote switch also disables the stage fleet tier. The completed Office compilation had the cache wrapper disabled, so it did not populate unit-cache entries: only independently existing matching entries might hit. Ordinary Cargo lane reuse across the distinct Office and Stdio lanes is not established. A restarted `repo components iterate stdio --source-snapshot <the held snapshot root>` selects exactly Stdio and will not rebuild Office; it ensures the descriptor emitter and transpiler, which may reuse verified artifacts or rebuild. The lane pool may reselect Stdio's lane after cancellation, subject to ownership and fingerprints; changing wrappers can affect Cargo freshness. No restart or build was performed in this check.

## Space Attestation Check

The shared Space module publication is dated November 26 and has a component receipt but no adjacent `🧾️sources.json`. A bounded search of local browser products found no other Space component receipt or Space source list; searching its receipt's `sourceTreeDigest` across product and compiler JSON found only that receipt. The source verdict reader requires the canonical adjacent list, binds its digest to the component receipt, and compares every recorded row to the live tree. No authenticated exact-current replacement publication or supported restoration route was established by this search. The managed full-S rebuild remains the evidenced path; no files were changed to manufacture an attestation.

## Launcher Replica Interruption

The live door catches a sealed-module import failure and then imports a missing `🏛️sealed/🚦️trampoline/🛟️fallback/🟨️.mjs`. That fallback's declaration, schema and test exist, but the schema is only a validation schema; the test's policy `fallback/🔣️.json` and vectors `fallback/🧪️tests/🔣️.json` are also absent. These adjacent files bear close recent timestamps and the contract is incomplete, so no competing implementation was written.

A read-only cached Bun import of the trampoline exposed the underlying primary import failure: `Cannot find module './🛡️detach/🟨️.mjs'` from `🤝️shared-worktree/🖼️fixed-images/🟨️.mjs`. The image-detach schema explicitly names that bundle destination, and the canonical TypeScript owner supplies the exact required exports. A cached Bun bundle of that owner restored the missing module. The fixed-images suite first failed on the missing import, then passed all 13 tests and 93 assertions, including its Python policy oracle. Claim lookup returned no holder but reported 1122 pending updates, so it did not establish the absence of a remote editor.

After the bundle was restored, the direct trampoline import progressed to a separate missing export: `hostGrowthPastDeadlineV1` in `🌡️host-capacity/⛓️hold-and-wait/🟦️.ts`. The fallback policy and test vectors remain absent. No heavy build was started or active process disturbed.

## Image Availability Migration

The image availability module still eagerly spread a removed `policy.forceDetachArguments` field into an unused exported constant. The canonical guarded image-detach owner now controls actual detach operations; no consumers of the obsolete constant remained apart from its package re-export. Both declarations were removed. A direct availability import and decision probe passed. The reclaim test suite could not load because the separate `💿️image-detach/🧪️tests/🧰️helper/🟦️.ts` file is absent in the replicated tree.

The previously absent launcher fallback appeared during this work. `repo tools exec --light bun -- -e 'console.log("repo launcher ready")'` exited zero through authenticated stored generation `52c6e9096b1d`. The live sealed import still reports a separate missing `withCleanupIssuedResourceControlV1` export, so the successful command is not evidence that the live launcher loads.

## Shared Publication Drift

The freshly staged Space receipt names component Wasm `46cd14753ff9966b8b6cd3b5a82ce21640f0cd0367d8d8797338f591766c946f` and source digest `e4e1cfbf458f1e68639d90a22f355b0c8b628d4497e36d8eac7d090f6c9b1f40`. At the December 16 check the production `readComponentSourceVerdictV1` reported 318 changed source rows, including 13 host-guest contract subjects. Office reported 415 changed rows and the same count of contract subjects; shared Stdio had no source list and was unattested. A comparison of the recorded lists found 11,995 common Space/Office paths and zero differing hashes over that intersection (15,191 and 14,593 total rows respectively). This shows continuity over the shared inputs, not a complete common-cut proof or current-live acceptance.

The managed `s` source-cut launcher holds a coherent cut, but builds the boot closure and activates the healthy selected subset; Office membership must be demonstrated by its receipt. Its retained digest option is limited to GIS scope, and no existing source-cut Office completion promotion into the S cut was found. A managed `components iterate space --source-snapshot <current managed snapshot>` may reuse a matching warm lane and produces a source-bound Space publication, but live S still refuses a component whose contract drifts while building. A current shared S/XLSX proof therefore needs current Space, Office and Stdio publications and checked activation membership; retrying only Space is insufficient. No build was started for this check.

## Held Full-S XLSX Scope

The current 75-component S session's app-scoped boot closure is only `space`. The new declared XLSX scope adds `stdio-office` and its dependency closure: production closure evaluation returned `space`, `stdio`, `stdio-office`. `repo dev playground s react prototype --source-cut=xlsx` captures that selection, builds the full scoped selection before activation, refuses any failed component, requires each selected source current against the held cut, and verifies that the activation receipt includes Office. The retained-cut form is `--source-cut=xlsx@<64-hex-digest>`.

Language-neutral parser and activation fixtures were added first; each failed before implementation and both now pass (16 assertions), with SQLite checks. The existing GIS linked-cut test also passes. The prepared-flow suite cannot import because the replicated runtime is missing `withCleanupIssuedResourceControlV1`. An existing held-policy suite independently fails its draw fixture because its current policy does not include draw; GIS, norm and draw policy were not changed. The local typecheck did not complete and was cancelled. No full launcher build was run, so the real held activation and browser journey remain unverified.

## Routing Cleanup Recovery

Restored `withCleanupIssuedResourceControlV1` in the routing owner and its package exports. Explicit cleanup children inherit their parent's real cancellation, deadline and custody, and can pass an admission closed by a recorded failure while their scopes remain live; ordinary work and dead or drained scopes stay refused. The new JSON lifecycle fixture and SQLite oracle were red before the export and now pass alongside the existing contained-failure laws: 13 tests, 41 assertions. The direct trampoline import now proceeds past this export but stops at another missing replicated export, `planSupersededProgressRetirementV1` in cache headroom closure policy. The live launcher is therefore still not verified.

## Retained Overlay Custody Port

The retained Cargo recipe replay imported require and recheck guards from the custody module, but that module instead directly imported the development cut and lacked the expected port exports. Restored the existing intended boundary: the actual cut owner binds its guard functions into custody once, replacement is refused, and unbound use fails closed. The guarded functions still check the issued invocation, retained cut, control refinement, overlay inode and snapshot digest; recipe replay continues to invoke the physical recheck. This removes the static custody-to-development cycle without substituting a forged receipt.

The pre-existing retained binding test failed on the missing export before the change and passed both cases afterwards. The retained overlay and recipe suites also passed 15 tests and 104 assertions, including forged overlay and changed inode refusal. No heavy build was run.

## Prepared Product Producer Gap

The held launcher imports `⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🤲️producer/📸️playground.ts`, which is absent. Its adjacent `🟦️.ts` provides the independent shared producer and exclusive retirement primitives, but the live tree has no call sites for their shared resource name or exclusive retirement function. Whole-image reset including interrupted-retirement resumption is in `♻️reset/🟦️.ts` at `resetRepositoryCacheNamespaceV1`; unsupported-publication reset is in the same file at `resetInactiveCachePartitionControlV1`. Neither currently takes the documented producer exclusion.

The PDF ticket's `📓️product-lifetime-gap-1215.md` describes the intended two-sided pin and reports an independent three-test lease suite, but that suite and the producer wrapper are absent from this tree. A bounded filename search of retained checkout snapshots found no `📸️playground.ts`; no authenticated complete original patch or alternate producer using this lease was established. A partial wrapper would not prevent the existing reset paths from retiring products. No wrapper or maintenance change was made; this safety boundary remains unresolved.

The requested two-sided recovery exposes a further interface gap: the unsupported-publication opener calls `withInactivePublicationRecoveryV1`, whose `reset` port returns `Promise<void>` and whose adapter discards the reset result before unconditionally calling `open`. The only existing bounded retry is for unsettled inspection errors, not a held producer. Once a producer pin is live, a child product open that discovers an unsupported publication can reach this reset while its own parent holds the pin. Waiting for exclusive custody can deadlock; treating a failed nonwaiting claim as successful reset permits an invalid open. A non-poisoning `CallerAnswerV1` exists, but this owner does not handle it as a held result or propagate it to an owner that can release the pin. A safe implementation requires an explicit held/refusal and ownership-aware retry contract across this boundary. Neither side was changed without that contract.

### Two-sided recovery completed

The missing prepared-playground owner now holds the canonical shared products-producer lease for the entire prepared body, with the products store closed before that body. Both whole-image retirement (including resume) and inactive-publication reset now attempt the matching exclusive lease before mutation and report `held` when a producer owns it. Maintenance preserves `held`; the inactive-publication adapter maps it to the recovery owner's explicit non-poisoning refusal. The leases catalog stays under issued caller custody. Other partitions keep their existing paths and reset checks.

A neutral lifecycle fixture and independent SQLite check passed with the real shared/exclusive lease primitives (1 test, 5 assertions). Existing isolated whole-image profile tests passed 18 tests and 95 assertions after their injected ports were updated; synthetic inactive reset tests passed 14 tests and 36,118 assertions. The recovery owner suite passed 8 tests and 802 assertions according to the native agent. The reset module also transpiled. Tests used ticket-owned synthetic paths; no real cache reset or heavy build was run.

### Prototype component selection

The held plan imported selected-declaration parser and selector exports that were missing from the development contribution schema owner. Restored them on the existing closed v1 declaration parser, requiring distinct production and alternate packages and exact prototype profile, app scope, plugin, variant and app. A language-neutral fixture independently validated against the existing JSON schema failed first on the missing export, then passed all 10 assertions. No build was started.

### Prototype source owner

Restored the alternate source-owner parser using the discovered production component as authority. It requires the exact source-owned manifest, alternate package and component identity, cdylib and shared Cargo workspace, and compares component metadata to the unique production owner while retaining the alternate crate path. The live XLSX declaration test failed first on the missing export, then passed all 6 assertions, including mismatched identity and manifest rejection. No build was started.

### Factory publication boundary

The missing browser descriptor verifier is restored: the browser pack must equal the retained model pack, and the browser JSON is checked against that canonical semantic pack. The neutral exact/tampered cases failed on the missing export first, then passed all 6 assertions against an independent SQLite decision.

The missing prepared factory-roster accessor is part of a larger lost plan implementation. The PDF ticket `held-factory-roster-recovery-2058.md` documents the previously complete plan, inventory, held verification, and independent roster partition; the referenced source cut `72450b1587eb` has been retired and none of the remaining cuts contains its exports. Current code also lacks `componentSnapshotFactoryRostersV1`, `componentSnapshotFactoryReleasePlanV1`, `ComponentFactoryRosterV1`, `factoryRosterMembersV1`, and `independentComponentRostersV1`. The authored `factory-shards` parser and neutral roster fixtures survive. No current Cargo manifest contains `factory-shards`, but a blanket empty roster would bypass the documented custody when such a declaration is added. Reconstructing the owner requires physical manifest, WIT identity, workspace and cdylib checks, exact source-cut and held batch declarations, and cut rechecks; no placeholder was added.

### Factory plan and XLSX profile recovery

The source plan now reconstructs factory inventory from the selected physical catalog owner and declared shard manifests. It checks unique owner, exact package and WIT identities, common Cargo workspace, cdylib target, non-discovery and compatible profile before substituting the shard package inventory for prototype planning. The independent roster proof checks a complete disjoint partition of the full pass plan. The held accessor was restored separately by the coordinator. Neutral membership, inventory and partition suites passed 3 tests with 61 assertions; the existing held-plan suite passed 4 tests with 65 assertions. A direct current-source XLSX plan selected the declared alternate and verified no source-authored factory roster.

The same direct check initially exposed a profile mismatch between the XLSX alternate and its lean production package. The alternate is now explicitly included in the authored prototype lean policy; the declaration-driven regression failed before that edit and passed afterward. The adjacent factory-shard suite has one unrelated live-source failure: its PDF release test expects a creation target while the current PDF manifest contains no factory-shards or creation target (4 passed, 1 failed). No PDF declaration was changed and no heavy build was run.

### Restored XLSX scoped request after concurrent overwrite

The latest request schema had lost the XLSX scope and the parser hardcoded only GIS and Norm. Restored `xlsx` to the authored scope map and request enum, and made parser scope recognition follow that map. The prepared launcher had also reverted to building only the boot closure; XLSX now builds its complete selected Space/Office closure and stops on any component failure. Activation still requires every selected current component and an Office receipt.

The scope fixture failed before restoration and passed 10 assertions afterward. The prepared launcher fixture passed 11 tests and 505 assertions, including the XLSX selected build; the activation scope fixture passed 6 assertions. `repo dev --help` displays both XLSX forms, and the live parser accepted the exact supplied 829708a9f13243f777026b46ee8c8ecef4a59fabb4f05cf3dfd5e3994f021daa digest. No heavy build was run by this recovery.

### Exact-cut pinned emitter replay investigation

The genuine publication is `.cache/b/p/m/ep/darwin/f34c6147b0baf2c66092f57be028ce7eee446a4f712df098c2a1fe8a54e72c5a`. SHA-256 of its executable, compilation receipt and index respectively is `5b7dec1a7472cb0fb9d233279e6615b533aba94d115926d4bfe19a90425cbd13:556fa64987846cbb64c0c5649b5b827eed55ea411fb7762001de4cf36b70a132:ade3ce4a50cc42cc603438c08b80c0b1e2d8876c82232c7d9b12aededa5c3507`. The pin tuple hashes to that exact publication key. The receipt reports successful Cargo compilation with cwd and manifest under `/Users/ueli/.lv/o/3f08/c/9a9cc4724a5f`, matching the retained-cut prefix; the actual managed verifier must establish the full custody and source continuity.

A safe prospective command, after the changes below, is `repo dev playground s react prototype --published-emitter 5b7dec1a7472cb0fb9d233279e6615b533aba94d115926d4bfe19a90425cbd13:556fa64987846cbb64c0c5649b5b827eed55ea411fb7762001de4cf36b70a132:ade3ce4a50cc42cc603438c08b80c0b1e2d8876c82232c7d9b12aededa5c3507 --source-cut=xlsx@9a9cc4724a5f9ffad1bf8bf42d7e43440e7d7b950d57aefa55f8e718ce3ed47c`. It is not currently admitted. The cut flag must remain last.

The request schema must narrowly permit a pin only when variant is s, scope xlsx and an exact digest is present. Both prepared selection construction and held-cut issuance must include the emitter Cargo preparation for this exact route, even with a pin; the existing `descriptorEmitterPreparedSelectionV1` only recognizes generation3d, stdio-xlsx, CAD and PDF, not s. The retained-emitter selector must choose `verifyPreparedDescriptorEmitterV1` for the scoped s request. That verifier checks exact held emitter selection, all three pin hashes, compiler origin and success, cut-relative source and Cargo freshness, then rechecks custody; it does not compile. The parent-to-child authority must explicitly derive the scoped child with the pin stripped only after the prepared demand is issued, matching CAD/PDF, rather than passing or bypassing the pin. Extend neutral request, child-authority and verifier-routing fixtures before changing these branches. Source-cut freshness must not be inferred from the pin alone.

No existing command allows this replay unchanged. Nothing was copied, staged, mutated, or built for this investigation. The verifier may still reject after custody and exact source checks; neither runtime saving nor successful admission has been measured.

### Scoped same-cut emitter pin support

The request schema now admits a published emitter for `s` only with the XLSX scope and an exact retained digest. The retained prepared batch and held proof include the emitter Cargo selection; the existing same-cut verifier checks the actual pin, compiler origin, observed source and Cargo freshness under issued custody. Only after that verification can the issued-demand child remove the pin from its delegated argv. Other S startup defaults and the CAD/PDF retained routes remain unchanged.

The request and retained replay regressions failed before the change, then passed: XLSX request and demand-child tests 18 assertions; retained replay and held preparation 7 tests and 77 assertions including foreign pin refusal; existing XLSX scope 10 assertions; existing child authority 19 assertions; prepared launcher 11 tests and 505 assertions. These are isolated tests with mocked verifier routing, not a live replay. The concrete pin and command are recorded in the preceding investigation; no heavy launch or cache mutation was made.

### Retained pin replay refusal

The real scoped pinned replay accepted its CLI and entered the retained overlay, but stopped before emitter verification at `workspaces.cargo.prepared-output-membership-conflict` for `Cargo.toml`. The retained preparation deliberately checks rather than rewrites captured workspace membership. A read-only independent call to `cargoWorkspaceMembers` against `/Users/ueli/.lv/o/3f08/c/9a9cc4724a5f` found 964 physical root-workspace members while captured `Cargo.toml` authors 949: 15 physical package directories are missing from the authored member list. This establishes a real captured-source mismatch, not a bad emitter hash or a verifier failure.

The original S source-cut route prepares selected component workspaces before capture. The unpinned S selection does not request the separate root descriptor-emitter workspace; the repository-wide preparation lock observed in the original run does not establish that root membership was settled. Adding that root preparation during retained replay exposes the captured mismatch, which cannot be repaired without changing the source cut. The safe current route is the normal same-cut replay. Optional S pin routing is not established end to end and should not be advertised as working for this digest; keeping it requires a separately verified fresh capture that prepares both component and emitter workspaces before capture. No proof was weakened and no production code changed during this investigation.

### Withdrawal of optional S pin

Removed the optional S-pinned request, emitter preparation and demand-child routing after the retained membership refusal. The normal exact `--source-cut=xlsx@9a9cc4724a5f9ffad1bf8bf42d7e43440e7d7b950d57aefa55f8e718ce3ed47c` request remains admitted; adding `--published-emitter` to that scoped request is refused. CAD/PDF retained emitter verification remains in place. Focused XLSX scope (10 assertions), child authority (19), existing GIS/PDF replay (4 tests, 44), and prepared launcher (11 tests, 505) passed. The Cargo membership and descriptor-emitter verifier were not changed.

### Full S XLSX boot closure and browser session

Live catalog projection selects exactly `space`, `stdio`, `stdio-office` for the scoped request; `space` is the S host and Office declares its Stdio dependency. The production Office component registers XLSX generic, strict, and transitional editors and viewers, and Stdio publishes the XLSX codec. The S entry keeps `S_FORMAT_CATALOG_V1`; its generated claims route `.xlsx` to the XLSX artifact.

Two concrete 75-versus-3 conflicts were found. Prepared activation was staging the full 75-plugin host session before requiring exact equality with the three selected healthy components. It now derives a filtered session and catalog only for the held XLSX scope, checks source-catalog closure and exact member count, and stages those selected rows. The S browser uses the GIS development entry, which had ignored the staged session and built its host boot from all 75 generated targets. It now consumes the cut-qualified `virtual:semio-playground-session` for S and admits only matching source-owned catalog rows, module URLs, dependency edges and activation data. Normal full S retains its full session; non-S GIS uses its previous catalog route. Missing or altered selected dependencies and URLs fail closed.

The real-catalog session regression passed 10 assertions, browser/production-entry regression 2 tests and 11 assertions, activation scope 6 assertions, and prepared launcher 11 tests and 505 assertions. An adjacent source-cut path suite had one pre-existing text-only assertion failure (5 pass, 1 fail): line 43 expects an old literal using `repoRoot`, while current Vite uses the authenticated `cutData?.sourceRoot ?? repoRoot`; its actual products, modules and session cut-root checks pass. No heavy build was run. Because Vite executes browser code from the captured overlay, a retained cut predating the browser edit cannot acquire the correction merely from live source; a new capture containing it is required. The parent statically imports its stage owner, so a process started before the fix may also require a managed exact-cut replay for activation.

A live/shared session writer uses the unqualified products root, so it does not address the cut-qualified session. A second held S launch on the same digest with a different component scope would address the same digest-and-variant session directory; no competing writer or resulting failure was observed. Avoid concurrent alternate-scope launches on the same digest while validating this run.

### XLSX scoped request reconciliation after replica overwrite

Restored the XLSX scope entry and request enum, with parser scope recognition derived from the current authored map. Peer BIM/CAD/PDF pin and child rules were retained. Restored the overwritten prepared-launcher choice to build the complete selected XLSX closure and refuse any failed component. The selected set still flows into fresh capture, retained proof, session projection, activation and the explicit Office receipt guard; the session and browser consumers remained present.

Both existing neutral regressions failed before restoration and passed afterward: scoped parser 10 assertions, prepared launcher 11 tests and 505 assertions. Retained child authority passed 19 assertions, and `repo dev --help` reports the fresh and digest XLSX forms. No heavy build was run by this recovery.

### Held S XLSX renderer package preparation

The exact S XLSX request now selects the existing held parent renderer producer, with Surface, Editor, NodeGraph and Puzzle. The frozen 7e0b child maps this request to its existing play facet, whose Vite input census requires those four cut-qualified Wasm package requests. The live parent uses the same package owner and destination contracts as that child; its retained reader checks the actual package publication and exact file roster, and its producer checks held renderer proof before building and after publication. Puzzle alone retains its existing default `RUST_MIN_STACK=8388608`, without overwriting an issued value. Its required generated registry exists in 7e0b.

The scoped route fixture failed before the policy change and passed 21 assertions after it, including wrong variant/scope/renderer/profile refusal, exact play-facet destinations, manifests and package-local stack behavior. Existing prepared-renderer suite passed 7 tests and 68 assertions. Read-only current-versus-7e0b comparison found the Vite artifact census, engine catalog, delivery mapper and child facet source byte-identical; physical Workspace member sets for Framework and root match the captured manifests. Retained preparation, excludes, and publication receipt admission remain subject to the actual managed replay. No heavy build was run by this recovery.

### Puzzle-free held S XLSX renderer and entry

Superseding the preceding four-package route, the authenticated held Vite channel now marks only S XLSX with the renderer facet and XLSX component scope. Its source-owned scoped entry uses the same S/GIS host bootstrap and format catalog with an empty set of Puzzle board session factories; the ordinary S and GIS entries remain unchanged. The Vite HTML and optimizer both select that entry from the authenticated scope. The parent prepares exactly the renderer facet's Surface, Editor and NodeGraph packages under the existing held renderer proof, and the XLSX-only Puzzle producer and stack override were removed. The selected Space, Stdio and Office closure remains mandatory, with any selected component failure refusing activation. This browser change requires a fresh source capture.

Focused tests passed: route and census 17 assertions; issued facet 15; channel schema and transport 19; scoped entry selection and direct bootstrap imports 11; prepared launcher 11 tests and 486 assertions; existing prepared renderer 7 tests and 68 assertions. The real owned child channel additionally passed all three ordinary held, GIS and XLSX cases, including exact scope and facet and invalid-secret refusal. The entry regression checks the entry and its directly imported bootstrap for Puzzle, rather than claiming a complete transitive bundle analysis. No heavyweight build was run during this change.

### XLSX request schema restored after subsequent replica change

The live request schema had lost the XLSX scope mapping and enum entry while its schema-driven parser remained intact. The neutral request regression reproduced refusal. Restored `xlsx` mapped to `stdio-office` in both schema locations, retaining the newer serve-existing restriction and other scope gates. Fresh and retained XLSX requests and Office selection now pass; the no-Puzzle facet, entry and three-engine census tests also pass (four tests, 53 assertions). The live prepared closure, authenticated facet, scoped browser configuration and parent renderer policy remain present. No heavy build was run.

### Early prepared renderer scheduler admission

Restored the selected XLSX component closure and refusal of any selected failure after a subsequent replica overwrite, preserving the newer serial-growth policy. Before expensive prepared renderer work, the held launcher now calls the same scheduler protocol compatibility function as the component driver with the captured source root, live origin, prepared-cut selection and invocation environment in the requested build mode. The driver retains its final comparison.

A neutral mismatch/match fixture exercising the extracted production launch failed before the change and passed afterward: a mismatch prevents renderer compilation, while a match reaches it. Together with the updated existing prepared-launcher suite, 12 tests and 498 assertions passed. No heavy build was run.

### Descriptor prerequisite ordering review

The existing held descriptor emitter selection excludes S; its descriptor prerequisite is instead owned by the component driver. Moving the conditional held emitter build alone therefore cannot move the S prerequisite ahead of renderer preparation. No emitter authority or production order was changed. The live XLSX parser, selected-closure launcher, authenticated owned-child channel and three-engine route passed together (16 tests, 522 assertions). No heavy build was run.

### Passive fresh-cut continuity review

Live XLSX request mapping, selected closure/fail-all, scheduler preflight, authenticated facet and scoped entry remain in place. The active d29bd1b070b6 source has the corrected scheduler protocol declaration `85301744de4ff077960e15deee9817f8bcccf92b56e1395b4dc950fffd32dd84` and no `SEMIO_DEBUG_GUEST_JOB` in the previously failing Rust receipt owner. The active log shows further compiler artifacts, not completion. The signed green migration remains split: the ready consumer references `row.signature.value` and a `verified` input while the green owner and receipt schema lack those contracts. Its relevance to this parent-prepared route has not been established.

Fresh-capture verification should follow the existing owner without competing compilation: inspect its terminal log and cut digest, verify the selected Space/Stdio/Office activation and Office Wasm receipt and digest against the same cut, then inspect the authenticated Vite session and mounted browser for XLSX create/open/edit/save/reopen. Treat the older standalone browser round trip and old green artifacts only as prior evidence; record any current compiler or runtime refusal at its actual boundary. No heavy command, source edit or competing compiler was started.

### Passive host-space recovery review

The cut-qualified products are in the mounted products partition. Removing files inside it would not itself prove host bytes returned, and no exact cut retirement owner was found in the inspected source. The existing product-lane retire command is a separate Rust unit-cache owner: `SEMIO_CACHE_RETIRE_PRODUCT_LANE=<id> repo run repo-cache-reset:cache-retire-product-lane`. It admits only a matching `product.json` key and lane identity, checks live profiles, holds recognized compiler locks and delegates retention-aware removal. Its explicit result is removed, held or refused. Physical recovery is a separate managed operation, `repo run repo-cache-reset:cache-reclaim-rust` or `repo run repo-cache-reset:cache-reclaim-wait-rust`, which may skip or refuse on live owners or lack of eligible slack. Host bytes must be measured from its result and filesystem afterward.

The q7134ea record names the active d29 descriptor emitter; keep it for active work and warm replay. Lane records list older duplicated Surface q153695/qafa013/q73e38a, Editor q9584a7/qfde04c/q9a14e1 and NodeGraph q3c798d/q3c3dd7. These records alone establish neither quiescence nor removable physical bytes; an exact owner must decide each candidate, and stopping d29 alone does not establish that the image is idle. No deletion, reclaim, command execution or mount mutation was performed.

### Manual inactive Rust image admission

Manual macOS Rust reset now opens the existing authenticated backing through the Native maintenance receiver rather than invoking the create-capable elastic partition opener and requesting another allocation before retirement. Existing recovery-specific pressure checks, ordinary/fair exclusive turn, original journal reservation, capture and retirement custody remain unchanged; an absent, unsettled or unauthentic image is not created by this route. Other operating systems and profiles retain their existing opener. The focused platform-selection regression failed before the change and passed afterward; with the existing fair-turn tests it passed 3 tests and 20 assertions. The extracted reset profile owner suite passed 18 tests and 95 assertions after updating its opener mock. No actual reset ran.

A separate pre-existing linked-dependency test suite reports two failures: live whole-reset source lacks its expected `dependencyImageUsersV1` guard, and the elastic regrow source may resume before its expected link check. This Rust-only opener change does not repair or validate dependency image retirement.

### Dependency image linked-user safeguards

Restored the whole-reset check of actual recorded and retained-snapshot dependency users before resuming retirement; a detected user emits its kind and path and returns held. Elastic regrow now checks existing links before pressed recovery or interrupted-retirement resume and also uses the retained-snapshot user owner. The prior linked suite failed before the change, then passed together with a production-function regression for linked refusal before resume (4 tests, 18 assertions). The updated reset profile suite passed 18 tests and 95 assertions. No image was reset or compacted.

A passive current consumer inspection refused with `Native directory inventory exceeds its owned bound`; it therefore did not produce a complete user roster. Independently, the checkout's `node_modules` link currently points into `.cache/b/d/m/j/82816453106c24a5663a/node_modules`. The inventory refusal is fail-closed and may explain a dependencies maintenance refusal, but it does not establish a complete cause for every prior attempt.

### Sealed reset execution and release dispatcher

Managed run `20261216T130205905Z-17573-yixsis` did not execute the live manual Rust opener: its own log reports that source promotion failed on missing signed-green exports and used sealed snapshots promoted at 04:39. Fault `5a90717a` refers to that older implementation; it does not locate the failure within the live opener versus reservation. Added an `opened` progress event after the actual image open and before custody/charge recovery, with focused 2-test/17-assertion verification. No physical reset was run.

The release receipt schema and verifier now match the authored dispatcher and grant-format fixtures; optional dispatcher is closed, platform-specific, distinct from frontend, and its stored bytes are independently checked. The frozen release staging owner observes and publishes a compiler-attested dispatcher when provided, signing the two executables separately. The associated verifier suite passed 2 tests/38 assertions and release staging suite 8 tests/218 assertions, including tamper refusal. The public release producer still compiles and publishes only the frontend. Its existing single-executable Cargo reader retires sibling digest pins, so nested acquisition of both roles would contend with or retire the first; a real multi-member custody-preserving reader and producer integration remain required. No unsigned fallback or synthetic proof was introduced.

The published Cargo implementation has no existing multi-member reader. Its single-file owner deliberately releases the publisher lease before a long consumer, pins by one digest, retires sibling digests, then holds and rechecks the pinned file. A safe paired extension must validate both declared files in one published inventory, atomically pin them under a pair identity, release the publisher lease, hold one shared pair lease, and recheck both identities and bytes after consumption. Nesting existing single-file readers or holding the publisher lease across source verification is not equivalent to that custody protocol. No paired-producer or custody-owner change was made during this trace.

### Paired published Cargo reader and release producer

Superseding the preceding limitation, the published Cargo owner now has an isolated pair reader: it checks one exact owner and two-file inventory under the publisher lease, hashes and atomically stages both under one pair identity in a separate pin namespace, releases the publisher, then holds one shared pair lease and rechecks both physical identities and digests before and after the consumer. The existing single-file reader and its sibling retirement remain unchanged. The release producer captures both declared CLI binaries in one Cargo plan, compares both captured and pinned receipts, stages both signed members, and includes both in the shared built-artifact roster. The Cargo capture selects binaries through `--bins`; repeated `--bin` flags would only select the first in the current capture owner.

Focused pair lifecycle and mocked actual-reader tests, release staging tests and release verifier tests passed 13 tests and 284 assertions. The pair test exercises publisher-to-pair lease order and refuses changed bytes and same-bytes inode substitution; its filesystem and lease ports are mocked. A real compiled paired publication and native storage custody have not been run. No heavyweight build or image operation was started.

### Manual Rust retirement recovers original journal charges

Promoted run `20261216T132119465Z-30130-2jvc5f` reached the new `opened` event and then exhausted capacity. The observed journal has one committed compiler-workspace allocation; the existing whole-journal verdict calls a single valid allocation `admitted`, and the old reset path incorrectly attempted a new artifact-store charge. Manual macOS Rust retirement now observes the actual journal under existing image/exclusive custody and uses canonical recovered lane reservations for one or more valid compiler-workspace allocations. A sole artifact-publication uses existing-only receipt recovery; empty, incomplete, persistent and mixed or foreign states refuse. The capture still rechecks the exact complete journal and reservations. Other profiles and recovery-only pressure routing are unchanged.

The new selector fixture failed before implementation, then passed against the actual Native journal verdict and an independent SQLite route oracle (23 assertions). The actual extracted reset profile owner and native whole-journal suites also passed; the earlier combined run passed 33 tests and 342 assertions before strengthening the selector test. No real reset or heavy build was run by this work; a newly promoted implementation is required for the official target.

### Lane image utility identifier

`disk-image-utility` is the schema's logical program identifier, not a local prerequisite to install. The owned TypeScript resolver and Rust attach/shard twins map it to `/usr/bin/hdiutil`; the d29 source contains both Rust mappings. The TypeScript shard create and resize owner was observed passing the symbolic ID directly to its command runner, while the separate grow owner applies `nativeImageProgramV1`. Earlier lane logs show the exact missing-PATH error followed by a home-lane fallback. Native agent owns the shard correction and reproduced the defect in the existing simulated fixture. No executable alias, PATH change, build or source edit was made in this review.

### Packaging agent touched-file inventory

This is a reconstruction from the retained work record and current paths, not a version-control diff: the replica has concurrent writers and some earlier source was overwritten or superseded. Paths below are repository-relative. A directory prefix on its own line applies to every indented suffix; each listed suffix names one file. Files described as shared were also edited by peers. The coordinator should reconcile against their and native's inventories before ticket closure; this list does not attribute all current contents of a shared file to this agent.

**XLSX scope, activation and browser**

`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/`
- `🌱️birth/🧬️schema/🔣️.json` (shared; XLSX mapping/enum restored more than once)
- `🌱️birth/📨️playground-request/🟦️.ts` (shared; schema-driven scope parsing)
- `🌱️birth/🧪️tests/xlsx-scope.json`
- `🌱️birth/🧪️tests/xlsx-scope.test.ts`
- `🎮️playground/📸️prepared/🟦️.ts` (shared; scoped selected closure, failure guard and scheduler preflight)
- `🎮️playground/📸️prepared/🧪️tests/🟦️.test.ts` (shared fixture/mocks)
- `🎮️playground/📸️prepared/🧪️tests/🔣️.json` (shared)
- `🎮️playground/📸️prepared/🧪️tests/scheduler-preflight.json`
- `🎮️playground/📸️prepared/🧪️tests/scheduler-preflight.test.ts`
- `🎮️playground/📸️vite-cut/🟦️.ts`
- `🎮️playground/📸️vite-cut/🧪️tests/xlsx-facet.json`
- `🎮️playground/📸️vite-cut/🧪️tests/xlsx-facet.test.ts`
- `🎮️playground/📸️vite-cut/🧪️tests/🌐️channel.ts` (updated existing owned-child regression)

`🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/`
- `♻️activation/📸️prepared/🟦️.ts` (shared; selected-session activation)
- `♻️activation/📸️prepared/🧪️tests/xlsx-scope.json`
- `♻️activation/📸️prepared/🧪️tests/xlsx-scope.test.ts`
- `♻️activation/📂️paths/📸️source-cut/🌐️channel/🧬️schema/🔣️.json`
- `♻️activation/📂️paths/📸️source-cut/🌐️channel/🟦️.ts`
- `♻️activation/📂️paths/📸️source-cut/🌐️channel/🧪️tests/🟦️.ts`
- `🎮️playground-session/🏃️execution/🟦️.ts` (shared; session projection)
- `🎮️playground-session/🧪️tests/🟦️.ts` (shared)
- `🏗️builder/🌐️vite/🟦️.ts` (shared; authenticated scoped entry)
- `🏗️builder/🌐️vite/📋️scope/🟦️.ts`
- `🏗️builder/🌐️vite/📋️scope/🧪️tests/xlsx-entry.json`
- `🏗️builder/🌐️vite/📋️scope/🧪️tests/xlsx-entry.test.ts`
- `🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📸️prepared/🧬️schema/🔣️.json`
- `🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📸️prepared/📋️contract/🟦️.ts`
- `🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📸️prepared/🟦️.ts`
- `🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📸️prepared/🧪️tests/xlsx-route.json`
- `🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📸️prepared/🧪️tests/xlsx-route.test.ts`

`✏️s/🧑‍💻dev/🎭️variants/🌍️gis/`
- `🚀️entry/🧩️boot.ts` (shared; session-authoritative S bootstrap)
- `🚀️entry/📕️xlsx.ts`
- `🏗️builder/🌐️vite/🟦️.ts`
- `🧬️schema/📕️xlsx-entry.json`

**Retirement, product custody and routing**

`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/`
- `🤲️producer/📸️playground.ts`
- `🤲️producer/🧪️tests/lifetime.test.ts` (shared fixture owner)
- `♻️reset/🟦️.ts` (shared; product exclusion, manual Rust existing-image opening/charge recovery, linked dependency guard, progress)
- `♻️reset/🧰️maintenance/🟦️.ts` (shared; dependency links)
- `♻️reset/🧪️tests/📋️profiles/🟦️.ts` (updated injected mocks)
- `♻️reset/🧪️tests/manual-existing.json`
- `♻️reset/🧪️tests/manual-existing.test.ts`
- `♻️reset/🧪️tests/🔗️linked/linked-reset.test.ts`
- `🏪️store/🎟️reservation/🟦️.ts`
- `🏪️store/🧪️tests/retirement-reservations.json`
- `🏪️store/🧪️tests/retirement-reservations.test.ts`

`🧰️framework/🔨️modules/🏃️process/`
- `🧭️routing/📥️invocation/🏃️process/🟦️.ts` (shared cleanup child restoration)
- `📦️packages/🟦️typescript/🧭️routing/🟦️.ts`
- `📦️packages/🟦️typescript/🧭️routing/📥️invocation/🏃️process/🟦️.ts`
- `🧭️routing/📥️invocation/🏃️process/🧪️tests/☣️retry-after-tracked-failure/cleanup-class.json`
- `🧭️routing/📥️invocation/🏃️process/🧪️tests/☣️retry-after-tracked-failure/cleanup-class.test.ts`
- `📦️artifacts/🏗️native-build/💾️storage/🍎️image/⚖️availability/🟦️.ts`
- `📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/⚖️availability/🟦️.ts`

The cached generated detach bundle was restored at `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🖼️fixed-images/🛡️detach/🟨️.mjs`; it is generated from its canonical owner, not a hand-authored compatibility layer.

`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`
- `🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🟦️.ts`
- `🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🧪️tests/retained-bindings.json`
- `🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🧪️tests/retained-bindings.test.ts`
- `🎛️commands/🛠️dev/📸️cut/🟦️.ts` (shared retained custody binding)

**Prototype and factory recovery**

`🧰️framework/🛍️products/💻️os/🔨️modules/`
- `🧑‍💻dev/🧩️contribution/🧬️schema/🟦️.ts`
- `🧑‍💻dev/🧩️contribution/🧪️tests/prototype.json`
- `🧑‍💻dev/🧩️contribution/🧪️tests/prototype.test.ts`
- `🔌️plugin/📇️registry/🔎️discovery/🟦️.ts` (shared source-owner parser)
- `🔌️plugin/📇️registry/🔎️discovery/🧪️tests/prototype-source.test.ts`
- `🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts`
- `🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🧪️tests/browser-factory.json`
- `🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🧪️tests/browser-factory.test.ts`
- `🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🟦️.ts` (shared source-authored roster projection)
- `🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/📋️roster/🧪️tests/inventory.json`
- `🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/📋️roster/🧪️tests/inventory.test.ts`
- `🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🧩️prototype/📋️selection.ts` (shared alternate-profile selection)

The coordinator separately restored the held factory accessor and related discovery work. The exact path of the earlier prototype lean-policy edit and any additional early roster fixture edits should be reconciled with the coordinator's record; the retained context does not establish their filenames confidently enough to list them as this agent's edits.

**Paired release and Cargo custody**

`🧰️framework/🛍️products/🦑️repo/🔨️modules/`
- `💻️client/🔌️mcp/🔨️build/📦️release/🔣️.json`
- `💻️client/🔌️mcp/🔨️build/📦️release/🟦️.ts`
- `💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests/🟦️.ts`
- `💻️client/🔌️mcp/📥️installation/✅️verification/🟨️.mjs`
- `💻️client/🔌️mcp/📥️installation/✅️verification/🟨️.d.mts`
- `📚️library/⚡️caching/📦️artifacts/🏗️native-build/📥️published/🟦️.ts`
- `📚️library/⚡️caching/📦️artifacts/🏗️native-build/📥️published/🧪️tests/pair-custody.json`
- `📚️library/⚡️caching/📦️artifacts/🏗️native-build/📥️published/🧪️tests/pair-custody.test.ts`

**Superseded and temporary work**

The optional S `--published-emitter` request, routing and corresponding test additions were removed after the exact retained replay exposed stale root Cargo membership. Existing CAD/PDF emitter behavior and the ordinary XLSX scope were retained. The temporary XLSX-only Puzzle renderer producer and its stack override were removed when the separate authenticated XLSX entry changed the required census to Surface, Editor and NodeGraph; the independent Puzzle serializer fix belongs to native. The experiment that added emitter-order cases to `scheduler-preflight.json` and `scheduler-preflight.test.ts` was reverted; their scheduler mismatch/match coverage remains. Ticket-generated diagnostic logs remain under this ticket's `🗑️generated` for the coordinator's eventual cleanup. This inventory and research are in `packaging-dec15-verification.md` itself; the ticket remains open.

### Warm reuse after d29 compiler error

The active d29 pass reported `E0432` for `crate::ArtifactReservedJob`, then continued Cargo keep-going work to 642 compiled and 123 reused units, with one unit running in the last sampled progress line. It cannot provide a successful full activation with that failed pass, but terminal settlement can still preserve useful independent unit work. No completion time can be inferred from this sample.

The `pc40ca5` lane record binds workspace, three component packages and origin `3a20728145e9a3ee1f9b9210c44eb4322263be81d1ebdb9070a602bfb6155e3d`. The component lane owner derives origin from the SHA-256 of the physical source-root path; the pool requires equal origin for a warm match. A fresh authenticated source cut has another physical root and therefore cannot directly reuse this lane, even if its files survive. The current log reports unit-cache activity; content-addressed cross-cut reuse may occur, with no established hit count.

At the passive sample, live wire schema canonical hash was `85301744de4ff077960e15deee9817f8bcccf92b56e1395b4dc950fffd32dd84`, while live scheduler manifest declared `9dc0003d115f0f66fe43e9dc8a7f1ac15261aa00ed17708f24b62bc374cc9e12`; d29's schema and manifest both declared the former. A fresh capture from the incoherent live sample would fail the scheduler preflight. The XLSX scope mapping/enum, selected closure/fail-all, preflight and scoped browser route remained present. Recheck live source coherence and the actual native fix immediately before any fresh capture; no process was stopped or build started here.

### Idle collector promotion and scoped selection

The promoted live graph refused two missing exports in the idle owner. Restored the schema-owned admission policy, reserve-sensitive plan, and its paired image reclaim verdict/reason exports from the authored policy and existing language-neutral vectors. The admission fixture failed before restoration, then passed all 32 independent Python and Rust-vector combinations (5 tests, 86 assertions).

The adjacent existing scoped collection regression exposed a separate lost selection: idle collection ignored the selected images and could collect dependencies and retire unrelated images. The idle owner now forwards selected images, skips dependency collection unless selected, and only performs broad retirement for an unscoped non-dry run. The command maps parsed area selection to the selected image set, conservatively excludes images containing explicitly excluded areas, and passes the set to the owner. Its parser also accepts bare `--idle` only for `gc` and rejects duplicate or valued forms. The scoped ledger regression failed before repair and passed 8 assertions afterward. The combined admission and idle suite passed 15 tests and 135 assertions; its existing integration test exercised a throwaway image, not repository cache images.

Additional files touched for this recovery:
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🛌️idle/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/⌨️command/🟦️.ts`

### Fresh-cut publication and activation review

The held S XLSX parent stages the exact selected component closure and refuses any selected build failure. Activation projects the selected session and catalog, reads each component's staged source verdict against the held root, requires the complete current selected set, and checks that every selected member including `stdio-office` appears in the activation receipt. The authenticated channel selects the three renderer packages and scoped browser entry.

The prepared renderer owner can reuse a previously published package only for an exact retained source cut; product paths and product-lane keys include the source digest. Its authored renderer product request sets `unitCache:false`. No existing supported cross-digest renderer receipt transfer was found. S does not select the separately pinned held emitter; its component driver uses the ordinary authenticated emitter path. The earlier optional S pin failed retained workspace membership. Component compilation does have its own content-addressed unit cache: the 5a10 log reached 631 compiled and 410 reused units after its projection error, but this does not authenticate a renderer package or predict future hit counts.

The sampled 5a10 log exposed only the first projection E0432 involving `semio_plugin_original_job_ownership`; no later distinct compiler error was present in the searched lines. No publication, copy, build or source edit was made in this review.

### Projection lifecycle source lookup

A prior exact investigation is `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️19/DEV-WFC-WORKING-FOR-ALL-ARTIFACT-EDITORS/projection-owner-investigation.md`: the same four missing EnvelopeJobs methods appeared in source cut `de9f5b40910a`. It describes the required paid source-bound birth and cleanup, metadata/mounted-operation and Store receipt authority, exact worker and payload ownership, mailbox paging, and paid cancellation/acknowledgment. Its historical scan found no complete owner or production ingress and removed an isolated render/dispatch chain; that conclusion must not be mechanically applied to later source. A bounded search of the retained 3f08 cut envelope directories found none of the missing method definitions.

Current source includes non-test MCP frame classification of projection command and frame variants in `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧩️artifact-app-frames/🔎️projection/🦀️.rs`, plus a wire parser and an explicitly ignored real-GIS host integration test in `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/🔁️exchange-turns/projection-gis.rs`. The bounded workspace search found no non-test host construction of the projection command variants and no projection-capture reference in S or Hub Stdio/XLSX sources. The instance implementation is not protected by a projection-specific Cargo feature. These observations identify no current XLSX acceptance caller; they do not prove generic feature removal safe. No source was copied, edited or built during this lookup.
