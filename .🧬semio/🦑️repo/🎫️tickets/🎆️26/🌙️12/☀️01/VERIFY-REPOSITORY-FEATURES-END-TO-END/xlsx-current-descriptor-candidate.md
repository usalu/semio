# Current XLSX browser descriptor candidate

The published prototype Office browser core has SHA-256 `b7f82b15ca1a496140476b62c1207ca53fea49f4613a72ab55ff271905d5a338`, descriptor `87a202cf8bbed6c10d1849d2dd962e86f18e67ffd9f24fc02709d605ae7ad214` and source tree `034239a3d947efd1fea85c35e6b32b8dadd9a1626f3c80a198f7842c2e29733e`. The actual publication checker currently reports 57 changed and five missing recorded XLSX/ZIP paths, with no required omissions. The existing publication is therefore useful for its old seal only, not current-source acceptance.

The published Darwin prototype descriptor emitter is `.cache/b/p/m/browser/prototype/tools/descriptor-emitter/darwin/semio-plugin-describe`. Its retained Cargo receipt reports successful construction. A read-only authored-input hash comparison found 160 changed and one missing of 2,091 distinct workspace paths. This conservative comparison is not a full implementation of the freshness checker, but the changed Rust inputs already rule out direct current-input reuse. No newer candidate was established in this audit.

The narrow existing publisher target is `repo run @semio-tech/os-plugin-describe-rs:build --configuration=prototype --parallel=1 --exclude-dependencies`. The task uses the actual freshness-checked descriptor emitter publisher. Excluding graph tasks does not exclude its Rust dependency closure; its memory demand, actual cache reuse and result remain unmeasured. Use the normal Office component build afterwards, then validate the live current source inventory, descriptor and component receipts and browser transpile binding before invoking the browser gate.

The 4,096 MB waiting request with ID `6aZEJMV_aU3fHFn46NJotg` is labeled `edit-health typescript`, not the descriptor producer. Its PID 19431 resolves to the shared-worktree replica supervisor, and the request records that process start time. It was not modified or cancelled.

## Managed descriptor retry

The direct descriptor owner script refused startup because it requires the original parent Script process invocation. It did not build or publish anything. The supported managed prototype target is running as session 75462 with its own progress log and one build slot.

The managed command tried to capture a source snapshot. It received EBUSY while removing the existing repo-3 lane and explicitly fell back to the live tree. It is now waiting for ordinary host admission under memory pressure. Any emitted descriptor must pass the normal provenance and freshness checks before the Office component can reuse it. Current-source browser acceptance still requires the separate sealed component and publication checks.

The Bun prerequisite and freshness suites passed 22 individual tests in a terminal run. The broader attempt was stopped by the host Warden before the component-receipt suites produced a verdict.

## Native backend diagnostic

The managed Nx descriptor process is alive but remains in `nx:graph-inventory`. Repository process diagnostics reported sustained low CPU and an inventory lease held for more than 2,000 seconds. A read-only native-backend plan with one owner, workers off, and dependency tasks excluded reached the shared graph planner and encountered the same host Warden wait. The direct-source admission implementation restricts inference to the admitted owner and retains foreign input facts, so selecting another backend does not remove that shared prerequisite.

The diagnostic plan was cancelled after identifying the shared wait. The original build continues with its leases. No new descriptor was emitted by the diagnostic.

## Managed Office driver

The component driver checks the descriptor emitter against the pinned component source and runs the same native emitter publisher used by the standalone target. It can do this under its own issued invocation and freshness checks. This gives the Office build a supported path without waiting for the standalone target to finish its graph inventory first.

After process and lease inspection showed the standalone target still in graph inventory, I cancelled that owned run and launched the regular Office build-and-replay driver with source snapshots. Its input gate validates the two ECMA profiles. If the component publishes, the driver checks its source, descriptor and transpile receipts before starting browser replay.

## Verify a captured Office source checkout

The active Office component driver captured source at `.cache/s/f92ce0c9edcf`. The formula calculator, formula vocabulary, shared formula rewrite, structural recalculation and shared-cell classifier inputs match the live files byte for byte. The retained insertion source and crate manifest changed after capture to resolve the preparation type from its defining crate. Evidence from this build therefore applies to its captured source. The driver still enforces the current-source publication check before browser acceptance.

The replay verifier now accepts `--publication-check --sealed-source-tree <receipt digest> --sealed-source-root <captured checkout>`. It checks the published descriptor against that checkout and recomputes the receipt's required Office, XLSX and ZIP source comparisons against the checkout. The named checkout check requires both the receipt digest and an empty source drift list. The default publication check still compares the live sources. A successful captured checkout check can enable a separately recorded sealed browser replay.

A synthetic publication and two checkouts exercised acceptance for matching source, rejection of a wrong receipt digest and rejection of changed files. The check also rejected live drift through the default gate and rejected a source root supplied without the publication check. The synthetic fixture substituted the transpile binding so that this test isolates the source verification logic. The actual component and transpile checks still depend on the managed publication. No fresh browser result was available when this note was written.

The verifier passed six focused checks on a synthetic publication, including rejection of a changed captured file and rejection of a wrong tree digest. With the actual installed core `b7f82b15ca1a`, the live and captured checks both exited 1 with 60 changed source rows and five missing rows. The browser dry run selected 17 Strict and 16 Transitional cases. The running XLSX dev endpoint on port 6073 responded HTTP 200. No fresh browser result was produced at this observation.

## Required retained mutation inputs

Replay now requires the retained insertion entry point, both preparation alias sources, and the retained Store shared-cell classifier. All four are production Rust files and exist in the active captured checkout. The installed core `b7f82b15ca1a` omits all four and was rejected by the updated replay check.

The installed component's 4,620 source rows contain no Cargo manifests or lockfiles. The native Cargo receipt already records the witnessed unit manifests, invocation and ancestor configuration probes, and the resolver lockfile separately. An add-dependency regression confirms that the current component provenance can stay unchanged after an observed Cargo manifest changes. The component receipt fix is in progress. This replay check covers the four named source omissions.

## Shared full replay selection and captured checkout verification

Both managed wrappers now request `--all-cases` from the replay itself. The full input gate passed 19 Strict and 18 Transitional selections, including two occupied-cell cut/paste variants in each profile. The captured wrapper accepts a named checkout and checks the same immutable publication before and after the browser command.

The publication regression suite passed with synthetic component and browser receipts. It accepted matching captured files after live edits, rejected a different tree digest and a changed file within the captured checkout, and rejected a different core after the simulated browser step. The fixture again exercises the default live-root path. Actual Chromium acceptance still requires a successful component publication.

## Cargo receipt consumption

The browser publication check now verifies Cargo manifests, lockfiles, toolchain inputs, configuration inputs and recorded absent paths when those rows are present in the receipt. An unexpected directory at an absent configuration path is treated as drift. A null digest at a mandatory Rust path cannot satisfy the replay source gate. The fixture reproduced a crash on a nullable receipt row before the change, then passed with the updated reader. The build already in progress captured the earlier producer. Fresh producer evidence remains necessary to verify the full path.

## Canonical browser receipt rows

The replay verifier rejects duplicate and misordered rows before hashing, along with invalid paths and invalid digests. Recording the same path twice with a newly computed source digest reproduced a false acceptance before this change. The existing Office provenance regression now distinguishes malformed rows from a well-formed inventory modified under the original tree digest. It passed, and the installed Office receipt still parses before being rejected for source coverage.

The focused framework component receipt, source roster, release projection and checkout suites passed 47 tests in total. The independent Python oracle matched the recorded normalized input digests. This validates the authored receipt logic. The active Office build continues on its prior capture and cannot validate the new producer.

## Captured checkout custody through replay

The sealed wrapper now forwards the captured checkout to the browser evaluator as well as both surrounding publication checks. A regression changed the live descriptor after the capture and verified that the pinned checkout still controlled replay admission. It reproduced a command-line refusal before the change and passed afterward. The browser step was mocked in this regression.

The combined adjacent browser-completion, byte-receipt and comparison Bun attempt exited 137. The host Warden ended its suspended 89 MB process before a test verdict, with active swap reported. The four focused receipt suites previously passed. The full XLSX input gate now passes 20 Strict and 19 Transitional selections, including both named-range workbooks. A current Office core is still required for actual Chromium acceptance.

## Verify the published browser bundle

The installed prototype contains both XLSX editor launch sessions. On port 6073, the Office bridge and transpiled JavaScript each returned HTTP 200 and matched their installed bytes. The installed old Office module has its transpile receipt but no whole-browser byte receipt. Its transpile receipt has 33 output rows; the served JavaScript differs from the original stage as expected after browser assembly, so its digest must come from the final publication.

Both the live and captured Office publishers write the final byte receipt under the built modules' `.r/💼️stdio-office/receipt.json`. This receipt binds the source and build identity to the complete installed module roster. The replay integration is in progress. This check is separate from application correctness; no workbook edit was executed by either HTTP request.

## Required Cargo manifests for live acceptance

The current-source gate now requires positive hashes for six specific Cargo manifests: the Office guest, editor Store preparation, the mutation crate, retained insertion, retained Store, and the formula calculator. It lists missing manifest paths in the publication evidence. The test removes the Office crate manifest, regenerates the source, transpile, and browser receipts with the same core, and verifies that the normal gate rejects it. The fixture reproduced false acceptance before this change and passes afterward.

A browser replay against a specifically named captured checkout can still report evidence for its matching Rust inputs and browser bytes when the older producer omitted Cargo manifests. The run reports that missing manifest coverage explicitly. It cannot satisfy the current-source gate. The fresh Office build, retained classifier, and bounded handback tests continue in their owned sessions.

## Store routing evidence in live acceptance

The current-source gate now requires positive receipt rows for the Store preparation crate entry and the shared-cell route implementation. A fixture omitted the route while retaining the same core and regenerating all other receipts. The live gate accepted that fixture before the change and rejected it afterward. The exact captured checkout path still identifies historical evidence and displays omissions. The full provenance audit, whole-browser receipt regression, and 12 replay-host controls passed.

A byte comparison against the live tree found four changed mandatory Rust source files out of 52 on cut `f92ce0c9edcf`: XML-edit inferences, two retained insertion source adapters, and the formula calculator. Three of the six mandatory manifests also differ, including Store preparation. All these paths still exist. The older cut predates the new named-range behavior, so any eventual captured replay must be interpreted against that cut. Current acceptance requires a build that includes the later changes. The XLSX entry page and Vite client on port 6073 returned HTTP 200, but no fresh Office browser receipt was published at this observation.

## Installed emitter and the active cut

The installed Darwin descriptor emitter carries a successful native receipt. Its 2,091 distinct workspace-file input rows were compared directly with both relevant source trees. On the active Office cut `f92ce0c9edcf`, 161 files changed and one was missing. Against the live tree, 166 changed and one was missing. The first differences include retained retirement and allocation-return code used by the emitter. These observations rule out treating the installed binary as exact evidence for either tree. No emitter was overwritten or substituted.

The active live acceptance receipt now also requires the native selection driver source `selection-native.rs`. The Office provenance regression passed with the extended source list. The captured Office process tree was observed in the stopped state under memory pressure, and the original managed session remains live. The independent retained classifier still has a live compiler driver.

The active Office descriptor build resumed and emitted another native compiler artifact. The current-source receipt gate now includes the request custodian source, and its provenance and final byte-receipt regressions passed. The managed browser publication and real workbook journeys still await a fresh artifact.

## Descriptor emitter dependency boundary

The emitter now imports `PackageDescriptor`, `CanonicalDescriptorValue` and the failure sentinel from `semio-framework-manifest-plugin`; `Budget` from `semio-framework-kernel-identity`; original turn types from `semio-framework-actor`; locale axes from `semio-ui-locale`; and the unchanged `pack_rt` bridge from `semio-os-pack`. The former facades re-export those exact owners. The OS kernel remains a dev dependency for the existing mutation-testing suite. The root Cargo lock block reflects these direct edges. The OS pack default `deflate` feature matches the OS kernel’s existing direct OS pack dependency.

This direct cut does **not** remove the full kernel/UI closure from the production graph: both `semio-plugin-interpreter-runtime` and `semio-plugin-guest-contract` directly depend on `semio-framework` and `semio-os-kernel`, and the manifest-plugin owner itself depends on kernel identity and UI locale. Removing the reachable broad closure requires a separate split or narrowing of those larger owners; a facade-only rewrite cannot claim that result.

A lightweight Python check parsed the manifest and lock, resolved and checked each path owner, confirmed the dev-only OS kernel and unchanged codec call, and passed. SHA-256 at this check: manifest `7208356cc63261d2ac277414eda66f811a99d1c2ada850245c5012b67562bc99`; emitter source `03ba47db6249125067a9d02b4e388544dbcd96a5f0931cf10fe64898f5b6893c`; root lock `56dfa76625d603cd53bf878d66722169e78c270c0e933295c89c0683313c5774`. A scoped Cargo tree query was cancelled after the tool capacity gate reported crowded swap and short memory; no compilation or artifact replacement was attempted. The active build remains undisturbed.

## Guest contract dependency boundary

The guest contract now names `semio-framework-diagnostic::Fault`, `semio-os-store-codec-registry::composer_registry::IoKey`, and `semio-framework-kernel::ColdDocumentPairPage` directly. The former framework and OS facades re-export those exact types, preserving public identity; no test in the contract source needs either facade. The root lock block was updated. The cold page is defined in the full framework kernel’s mounted `📥️cold-pair` module, so this change cannot eliminate that kernel or its UI dependency without an owner split.

A conservative manifest traversal (including optional and all target path edges) found that both broad facades remain reachable through the unconditional production chain `semio-plugin-guest-contract → semio-plugin-abi → semio-framework / semio-os-kernel`; the ABI manifest confirms both edges are normal unconditional dependencies. The framework kernel is also a direct normal dependency and itself directly depends on kernel UI. This does not claim a reduced final closure.

A lightweight manifest, source and root-lock owner-path check passed. SHA-256 at the check: guest contract manifest `760708b285c9685de58778ca1946c1c09433f74c67b0861de1f22a291a1e3d9b`; source `5c0e359182c289be5c02f1a0c1c2c508ee09554245f96fc9e585f32bb64e87`; root lock `5ff72abdd75911168494187babd2846e740edc4a24d2bc2acbeae65c06d9913b`. No native compile was started under the active memory pressure.

## Plugin ABI dependency boundary

The ABI and its mounted schema sources now use the defining crates for diagnostics, actor types, kernel types, Pack and replication contracts, SQLite and IO schema/control, OS IO and channel, Store snapshot capability, OS Pack wire codec, and VCS entity identity. The previous broad facades re-export these same items. The root lock ABI block was changed accordingly. Existing tests in mounted schema files now use the same owners. No codec or public value shape was changed.

A lightweight check parsed the manifest and lock, resolved every path dependency to the declared package, and checked all modified mounted sources for old facade paths. It passed. A conservative traversal of 275 first-party path manifests, including optional and all target dependency sections, found neither broad facade reachable from the ABI. It still reaches `semio-framework-kernel` directly, which itself reaches `semio-framework-kernel-ui`; this is not a claim that the kernel/UI closure disappeared. The interpreter runtime separately still depends on both broad facades. No native build or artifact replacement was attempted. At verification the ABI manifest SHA-256 was `a31563f0c2eba2adfc71f6cc541140808571867b19611e21ff04ed9fe80eca84` and the root lock was `a50155ef92cc08e6867c69b55276f853d3b12bdba0fdf8412b09a916241c7c6d`; concurrent lock reconciliation may subsequently change the latter.

## Downstream lockfile reconciliation

The initial dependency-array replacement overmatched and removed contiguous package blocks in 176 downstream locks. Recovery used the sealed checkout `.cache/s/f92ce0c9edcf` for the missing spans, preserving every surviving block outside the two affected owners and all surviving newer package identities. The recovery script rebuilt the spans in 175 locks, restoring 70,158 package block instances. The DIN 4108 lock had been regenerated concurrently and already covered the sealed package names. Its guest-contract trace edge was reconciled in an isolated package block.

Independent TOML parsing verified the archived package-name sets in all 176 downstream locks and counted 177 guest-contract, 177 plugin ABI and one emitter dependency block, including root. The recovered spans reflect the sealed checkout. Any intervening changes that existed only in a deleted block after that seal could not be independently verified. These checks cover the restored data and affected declarations. The current native build remains the authoritative dependency-resolution and compile check.
