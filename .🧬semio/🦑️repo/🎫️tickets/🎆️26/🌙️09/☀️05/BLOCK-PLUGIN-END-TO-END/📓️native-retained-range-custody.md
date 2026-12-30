# Native retained range custody

The native immediate exchange calls `settle_guest_blobs` in `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/🦀️.rs`. The background settle independently calls `serve_guest_blob` in `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/📦️kernel-runtime/🏊️kernel-pool/🛰️background-settle/🦀️.rs`. That function receives only an effect, and bounded BlobLoad validates addressed content but not current snapshot or operation. Neither is sufficient authority for CurrentByteRange.

The actor current-reference query derives current roots, revision, generation and incarnation from the instance in `🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs`. The existing native query publication consumer is conservative and does not apply all possible exchange fields or establish a fully ordered mounted lifecycle; see `📓️native-query-transport.md`.

The typed effect outbox retains `HostEffectOwner::Mounted` before ordinary effect extraction discards it. The original picker route checks that custody and reactor lifetime in `🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/🎞️raw-media/📤️picker.rs`. However, parked request registry effects are produced while the command remains pending and bypass that outbox; binding them requires a scheduler-issued request witness or a first-class parked scoped request preserving ownership. Guest-supplied operation and generation are insufficient. Even with that binding, native needs the current snapshot query before and after bounded tree traversal and cancellation, owner lifetime and ordering checks.

No range mount or test has been claimed. Blocker `g1-m16-1208` records the missing authority and query route.

## Ordered query settlement correction

The Shell previously observed and cleared typed result pages before committing the query publication lease. If the owner was retired between validation and commit, those pages escaped despite the failed lease. The bridge now separates acceptance from observation; the Shell holds the pages and effects until commit succeeds and restores both on refusal. The extracted-live `🧪️native-shell-query.py` regression invalidates the owner during acceptance and verifies neither typed pages nor the response are published, while successful settlement still observes its page. The focused run passed with its independent JSON expectation; this is not a full native crate or mounted UI test.

General nonempty query frames and surfaces remain suspended: the ordinary background converter filters AppFrame variants, while retained surface leases are handled by a separate request-specific rendering flow. Command ingress also needs its owning continuation; copying these into the effect-only route would silently lose work. An older publication already taken by a concurrent Shell drain is still outside the pool barrier, and requires a shared admission/consumer sequencing boundary.

## Native operation witness follow-up

The actual `ToolCancellationLease` exposes the original issuer key and verifies its app, document and operation cancellation claims within the guest. That Rust allocation cannot cross the component boundary to the native host. The mounted `exportBrepSource` action gives the Shell a result only after `handle_action` returns. Foreground exchange observes terminal pages before that return, so terminal can precede birth. The native terminal queue is destructive and instance-keyed. A host witness must bind a concrete mounted actor lifetime, account for terminal-before-start, cancellation and resync, and reject other owners before reading bytes.

The native invocation fold accepts both the correlated sequence and uncorrelated progress frames and replaces output with each nonempty output. Therefore its eventual Shell result is not necessarily the exact correlated birth frame. The signed browser worker instead establishes its exact action owner and start within the actor-owned turn, then observes terminal pages and routes subordinate effects in that order. Native needs an equivalent owned turn publication rather than a post-hoc tuple registry. Parked requests arriving before that binding must be deferred or refused.

No witness or range mount was added: the full-field query lifecycle and exact mounted operation custody are prerequisites. No range bytes are admitted by this investigation.

## Exact command correlation

The native invocation fold now keeps `operationId` and `generation` solely from the frame matching the command sequence. Uncorrelated frames still carry progress and interaction output; other nonconflicting correlated fields remain in the folded output. A progress-only frame cannot invent an operation birth. The neutral `correlation.json` cases and the existing reserved-verb interaction test cover the intended behavior. The extracted production helper passed against Python's JSON reader in run `20261229T161142550Z-15776-cjd1m7`; the native suite was not run, and the `repo test-file` dry run stalled before completion and was terminated.

The result remains a folded response, not a mounted-operation capability. An owned-turn start/terminal witness still needs the actual activation owner and terminal-before-start accounting at the actor boundary, plus the current snapshot barrier. No native reads were authorized.

## Native activation ledger increment

Native ProgramBridge now registers each ordinary created instance with its bridge identity and app, records the correlated `exportBrepSource` action birth, and retires the entry on owner destruction. The settlement observer records typed terminal lanes 9, 10 and 11, including terminals observed before the action returns; exact cancellation is recorded before dispatch and resync refuses the activation. Records are bounded and fail closed at capacity. Natural-source and unregistered instances do not get an entry. The ledger has no read capability or request admission API.

The neutral cases cover same-turn terminal suppression, late terminal, a foreign instance and activation retirement; the extracted-live Rust harness also covers foreign bridge/app, cancellation, capacity and terminal lanes. It passed in `20261229T161754334Z-5554-n0ok9e`; parse-only checks passed in `20261229T161814596Z-22037-ze6wub`. Full crate type-check and a mounted lifecycle test remain outstanding. Terminal publication can precede Shell observation, and the general ProgramBridge action entry has multiple trusted callers rather than an independently verified UI action witness. The ledger is not sufficient to authorize reads until those ordering and origin boundaries and the full-field query lifecycle are completed.

## Paid publisher terminal ordering

The operation ledger now lives with the native kernel pool. Background publication records terminal lanes before placing the publication in the visible queue; an admitted query outcome likewise records its terminal pages before exposing its lease. Publisher faults, overflow, and pool retirement refuse the activation. ProgramBridge activation, birth, cancellation, and retirement use that same owner-bound ledger. No read capability is exposed.

`🧪️native-terminal-publisher.py` compiles the production custody, paid publisher and publication-barrier logic with type-shaped transport records. It verified a lane-9 terminal closes the live operation before an effect can be taken and a terminal before its birth suppresses the later birth in a query outcome; all six tests passed in `20261229T162101235Z-57461-oqdpxw`. The existing barrier harness passed in `20261229T162129742Z-79064-gc5nvg`, and changed source syntax parsed in `20261229T162200886Z-1917-vjxwjf`. These are extracted tests, not a full native crate or mounted actor test. Capacity status at `20261229T1621` showed negative 959 MB headroom and seven waiting requests, so no whole build was admitted.

The full-field current-byte query route remains incomplete: the Shell has no general owner-qualified application path for all query-turn frames, surface leases and ingress, and an older Shell drain can still lie outside the pool barrier. The native action scope also lacks a signed UI-origin witness. Consequently no range effect is dispatched to storage.

## Exact native query gateway

The pool now refuses query reservation before submission if it still owns older frames, typed results, effects, fault or resync; those stay available to the ordinary background drain. The Shell accepts only a single bounded live response owned by the instance's sole outstanding query, with no ordinary effects, frames or surfaces, idle ingress and accepted typed settlement. Unsupported or delayed query turns stay in the lease and fail the query before storage. A retired response is never forwarded to the ordinary host-effect route, and the fallback turn is no longer routed before its caller handles its full outcome.

The language-neutral fixture and extracted production Shell, query registry and barrier passed with a nonempty receipt and refusal cases for mutation, surface, URI-like effect, pending older publication, delayed or foreign answer, cancellation and retirement before or after commit (`20261229T162725761Z-62350-5orq5k`). Registry and lease regression harnesses passed in `20261229T162609730Z-4132-dl9kdj` and `20261229T162708097Z-50096-xodp8y`; paid-publisher preflight/barrier and terminal tests passed in `20261229T162822687Z-5745-r5ljvf` and `20261229T162822687Z-5744-0rncpu`. Changed sources parse in `20261229T162850992Z-26077-vuy6tz`. The fixture supplies a receipt and type-shaped actor fields; it is not an actual mounted committed read.

Remaining constraints: an older publication already checked out by a Shell drain is outside the pool preflight; a refused unsupported outcome is retained behind its barrier until owner retirement; a refused submission can retain a request tombstone until retirement. The mounted owner and revalidated snapshot must still be coupled to an actual bounded range reader. Capacity remained negative at the final check, so a whole crate build was not admitted.

## Checkout, declined requests and mounted command

Native background takes now require a generation-qualified checkout. The Shell holds that checkout throughout its asynchronous publication drain and retains it until deferred effects, pending document loads, Shell I/O, deferred actions, active loads, owed refresh and clipboard work settle; query reservation refuses during checkout. An interrupted drain intentionally leaves query admission closed until owner retirement. The live extracted Shell/publisher/barrier harness passed in `20261229T163758483Z-46023-q7pz5m`, including mismatched checkout and pending-effect/refresh cases.

A pool-declined query now has a distinct kernel outcome, allowing ProgramBridge to discard only the original unsubmitted wait. Orphaned response IDs in the native-query partition are not returned as ordinary host effects. The registry harness passed four tests in `20261229T163636219Z-84151-d9wtj6`. A late response remains scoped to its exact pending owner or is discarded.

The actual `exportBrepSource` is an app command. Its resolved Shell command route now calls a mounted ProgramBridge entry that verifies plugin, app, command and activation before recording the correlated birth; unrelated owners and commands are denied by the neutral fixture (`20261229T164038028Z-53114-vd7skv`).

Until a request-bound range authority and lossless successful completion are available, native `CurrentByteRange` is explicitly returned as typed `os.current-byte-range-unavailable` by the existing same-instance effect continuation. The extracted production handler verified the refusal performs zero blob reads while ordinary blob loads continue (`20261229T164321990Z-32007-qvptz2`). Immediate continuation now uses the existing full `ExchangeOutcome::absorb`, preserving frames, effects, typed results, surfaces and ingress; the extracted source passed in `20261229T164511488Z-85536-o2b78p`. Background `fold_turn` still discards surface leases and ingress, and the guest request carries only its claimed tuple without request-to-operation custody. No successful retained read was mounted. Changed Rust syntax passed `20261229T164529519Z-95114-fj6qo6`; full crate compilation and a mounted actor test remain outstanding.

The Shell's checkout now also verifies the instance belongs to the exact ProgramBridge activation; ordinary and natural-source instances register their owner at creation. Foreign bridge ownership fails closed, covered by `20261229T164656394Z-37555-ovxjar`. A background publication can only be taken with the exact live checkout; the checkout stays held across the Shell drain and any deferred Shell work. The native source parse check after these changes passed `20261229T164706702Z-41526-tpuk6v`.

The positive range boundary remains unimplemented: the current effect crosses the guest request registry with only claimed operation fields. Native has no host-issued request-to-operation association, no current mounted-window witness on that effect, and no lossless general background completion route. The installed default is an error completion with zero storage access, not an authorized bounded read.

The checkout now remains held across pending URI application, original media, document opening/imports, guarded file work and native extension invocations. The same checkout can continue draining newer background work while the query gate stays shut, avoiding a turnover deadlock. Type-shaped Shell/pool verification passed `20261229T164918723Z-6234-6wkx15`. The final rerun of checkout, exact query, reply registry, mounted command, no-disk denial, full immediate continuation and source parsing passed in the `20261229T164956` run cohort. These checks do not replace a full native build or mounted actor test.

## Revocable operation witness

The pool now lends an `OperationWitness` only for an issued live operation on the exact bridge owner, instance and app. It captures a monotonic activation epoch and rechecks the owner, birth, terminal, cancellation and resync state; duplicate births revoke the activation rather than inheriting an ambiguous witness. ProgramBridge wraps it with its component-generation check. Extracted production custody tests passed in `20261229T165424348Z-66269-346dc0`.

This witness is not a window/session witness and is not connected to a range task or a successful byte read. Native session and window state currently remain mutable Shell-owned fields with no synchronous revocation lease to lend to a detached reader. A positive effect route must establish that lease and retain the background completion's surfaces and ingress before lifting the default denial. Full native compilation remains unadmitted at negative capacity headroom.


## Mounted window revocation increment

The native DocumentState owns a bounded window witness registry. Exact mounted command births can bind only a live witness for the matching plugin, process, app and mounted window; missing explicit windows use the actual focused window and refuse if that focus is unavailable or foreign. Displaced sessions, retired windows and dock topology replacement revoke outstanding scopes. Ordinary repaint and same-identity session refresh retain the scope. Terminal, cancellation, activation retirement, owner replacement and window revocation invalidate captured operation witnesses.

The extracted production-source window, window-state, selection, operation-custody, checkout and syntax harnesses passed. These tests are not a complete native build or an end-to-end read: the range handler still returns the typed unavailable fault. Successful range work still requires carrying the host-owned effect into a detached Shell task, exact query revalidation before and after bounded storage, and lossless continuation of all background fields. Full build remains unrun while build capacity is overcommitted.


## Background continuation crossing

The pool `fold_turn` destructures an exchange and drops its surface leases and command-ingress status. Even retaining those fields at the pool is insufficient: `take_published_operations` maps only invocation progress, completion, faults and effects into `OperationPublication`; the Shell drain has no consumer for a background non-idle ingress receipt, and its sole exact surface applicator currently admits transaction turns under an exact primary-session render owner. `deliver_extension_completion` also maps a full exchange to an InvocationResult while dropping frames, surfaces, typed results and ingress. The next connected change needs an owner-qualified complete-turn queue, an exact mounted-session surface applicator, a command-ingress receipt owner, and an effect completion that feeds this same queue. Sending the range through the existing generic effect queue cannot supply its exact request custody or lossless completion; routing it there is therefore not safe. The installed range refusal remains unchanged.


## Background split increment

`split_background_turn` now preserves the complete exchange while partitioning only pool-serviced effects into ordered completion turns; `fold_turn` calls it before its existing publisher. A source Rust test and language-neutral `background-fold.json` cover ordered range refusals; the separately executed extracted-source Rust fixture verifies every exchange field and retained effect ordering. Focused background split, refusal, checkout, and syntax harnesses passed. This is a preparatory fold only: the existing publisher still extracts and drops surfaces and ingress, so owner-qualified complete publication and lossless Shell consumption are not implemented. The full in-crate Rust test was not run during shared release capacity pressure.


## Exact witness crossing

Captured native operation witnesses now support exact bridge identity, instance, operation and generation checks combined with current liveness; ProgramBridge witness capture performs this check. Focused extracted Rust custody tests pass eight cases, including sibling bridge, wrong instance or generation and cancellation; syntax parsing passed. The full-turn owner-qualified publication lane is not implemented. Pool emission cannot own the ProgramBridge witness without a dependency cycle, and needs to carry the complete turn to the checked-out mounted bridge before witness capture.


## Scoped query lease authentication

The query registry can bind its exact original wait to a mounted operation witness and revalidate a single bounded reply against that same live bridge, instance, operation and generation. ProgramBridge has a lease authentication helper that checks lease instance, the existing conservative full-outcome gates and exact bound reply, returning the lease intact on both success and failure. Older publication must already be acknowledged. Existing generic query routing is unchanged; neither scope binding nor this helper is connected to a retained-range producer yet, and no storage is admitted. Extracted source harnesses for registry, lease helper, checkout and syntax passed. Full crate type-check, including Send bounds for the witness held in the static pending registry, remains outstanding.


## Lightweight scope and range origin

The query slot now retains only the kernel-pool operation witness, with an explicit compile-time Send and Sync assertion in the focused actual-source test. The scope is revalidated against the exact bridge at reply time. Wrong request and operation fail binding; the ordinary query response predicate and route refuse scoped slots. Registry and custody harnesses passed.

An owned query producer cannot yet prove which issued Block command originated a range request. `blob-port` constructs the request through the per-instance `RequestRegistry::request_retained`, bypassing the scheduler-owned `HostEffectOwner` path. The pool sees the actor instance but only guest-asserted operation fields. Moving that effect into a checked-out publication on the tuple alone would not prove request ownership, so native range refusal remains unchanged.


## Block retained ingress correction

Block 3D uses `📖️retained.rs` to create the requested tuple and `range-transfer.rs` to call `RetainedOriginalHost::current_byte_range_retained`. Its separate `original-ingress::issue_range` registers the request under a retained actor registry, instance and epoch, then queues the range effect. The scheduler owned `HostEffectOwner` is not present at this issuer: operation and generation are supplied by the worker request, while OriginalSlot records only request/instance/epoch. Thus the original ingress is distinct from blob-port, but still does not establish exact request-to-command custody. `range-authority.json` states positive and negative required cases; independent JSON evaluation passes. No owner mapper or native storage read was added without the two authorities together.


The neutral owner fixture has a Rust test consumer and an independent Python JSON check. The guest command receives plain ArtifactCommandInputs.operation values; StepContext carries original job identities, but neither a scheduler-issued owner capability nor a request-to-command binding crosses the retained original ingress. A typed owner constructor therefore remains deferred rather than treating those values as proof.


## Typed-operation retirement extraction

The consecutive paid retirement-run loop moved unchanged into the existing retained-command full-operation owner; the original call passes the same owner, grant calculator and inputs. No manifest dependency changed. Pre-move body SHA-256, call boundary and Rust parser checks passed. Cargo type-check and behavioral tests remain unrun during shared release capacity pressure; the move saves approximately 2.8 KB from typed-ops and requires the separate typing extraction to satisfy its cap.


## Native picker capability gate

The original-media chooser transport performs genuine page/receipt handling, but its queue accepts a guest loan and tracks session/controller plus package/component identifiers; it does not carry a scheduler-issued operation or revocable exact window witness. Native generation offers have a private producer lease and immutable digests but no signed-package attestation, and a missing generation lease currently counts as active. Consequently neither menu nor direct dispatch may claim the shared gate signed/current proof yet. The gate remains denied. Neutral `native-picker-owner.json` and the extracted actual shared-gate/window-registry harness pass matching, unsigned, stale-generation, revoked-window and sibling cases. The signed and generation inputs in that harness are synthetic and do not establish native issuance.


## Native local picker owner

Browser signed actor proof remains unchanged. Native ProgramBridge now has a distinct local picker owner: capture and every liveness check require a present accepted generation lease, exact bridge-owned pool activation and the original matching revocable window witness. The extracted-source Rust harness passes missing lease, sibling bridge, wrong instance/window, generation expiry and window revocation. This is only an owner prerequisite: no host-issued chooser request is bound and neither picker menu nor direct dispatch gate is enabled. Full crate type-check was not run during release work.


## Native chooser command receipt

Block `openImportBrep` now participates in mounted-command birth and exact window capture under the real `s.block.block3d@1/*#editor` surface. A command receipt with operation and generation is retained through deferred effects to the native picker boundary when the command birth is witnessed. Generic queues carry no receipt. The command exchange can flatten unrelated effects, so this is batch provenance, not a per-effect issuance authority: the chooser intentionally does not use it to authorize I/O, and the menu/direct gate remains closed. Extracted-source receipt generation and unowned tests, path checks, mounted-command fixture, checkout and parser checks pass; no full Cargo build was run.


## Picker effect custody crossing

Mounted typed operation publication places chooser effects in `OwnedHostEffect` with scheduler-owned origin, operation, generation and instance. The reactor intercepts original-picker effects and validates any mounted origin against native lifetime before adopting the picker. `picker_args` publishes only the loan and does not carry that owner through WIT; unowned effects are currently accepted by the generic reactor path. A proposed bounded action-origin receipt schema and neutral fixture specify exact owner matching, but neither a live wire nor native grant was added. App command origins may have no mounted action origin and need a distinct real command issuance proof; guest-supplied receipt values cannot supply it. Independent JSON fixture checks and reactor syntax parsing passed; Cargo tests were not run.


## Host-selected native picker grant design

The file-drop grant currently stores selected path, plugin/instance, operation and generation; it does not retain the picker request ID, exact bridge generation or a window witness. `issue_brep_picker` creates the `RequestFileOpen` using the command input and fixed request ID, while the reactor validates the scheduler-owned `HostEffectOwner` only internally and projects an ordinary guest-visible loan. No existing host-minted token or authenticated chooser receipt is carried from the Shell command through that fixed SDK issuance to the native host. A new cross-runtime owner receipt is therefore required; comparing the loan or the aggregate command receipt cannot replace it.

A safe design keeps the user-selected path in one bounded host-owned grant with the exact live NativePickerOwner and authenticated operation/generation, then accepts only an independently authenticated, reactor-admitted effect/request bound to that command. It consumes the grant once and rechecks owner before opening and before each read; cancellation, window replacement, bridge retirement, absent issuance or duplicate use revoke it. The selected path is never carried through guest data. The ticket design fixture and executable model cover matching, sibling, stale generation, revoked window, wrong request, unissued loan and replay. These are design checks, not a production implementation or proof that the cross-runtime receipt exists. Native UI remains gated.


## Native picker custody control admission

The reactor already retains mounted picker origin and exposes an exact loan-bound CustodyPage/CustodyAck exchange. The native kernel queue now admits only zero-extent custody-page controls and zero-extent acknowledgements with nonzero activation and action sequence; its existing queue admission independently matches the event instance, and the reactor retains responsibility for validating the issued loan, current document and origin. A neutral control fixture and extracted-source Rust test passed, including bad extent and zero origin cases; an in-crate regression was added but not run. No chooser, file access or menu gate was enabled. Next, ProgramBridge must drive Page/Ack, preserve all completion fields, compare the custody receipt to a genuine host-issued command-origin record and a live NativePickerOwner, then bind and consume the selected-file grant. App commands currently lack the mounted action origin required by the existing reactor page.


## Native custody receipt verifier

ProgramBridge now has an uncalled conservative verifier for Page/Ack receipts: it checks live exact picker-owner instance, caller-supplied current/cancellation state, complete loan, sequence, kind, zero extent, expected mounted origin and accepted phase, and refuses any unrelated exchange fields. A neutral fixture and extracted-source Rust harness pass exact and foreign/cancelled/stale cases. This does not drive the protocol, provide a host-issued expected origin, or consume a selected-file grant. A future caller must derive origin independently and revalidate cancellation and owner after every await. Native picker remains gated and full crate type-check remains outstanding.


## Mounted picker effect producer slice

The scheduler-owned `OwnedHostEffect` now exposes its existing mounted-action custody through one accessor, and the reactor app uses it only on a pending-picker outbox head. This preserves current behavior while making the actual producer boundary explicit. The neutral fixture and extracted actual-method Rust harness passed for mounted action, independent effect and mounted command without an action origin; both touched Rust sources parsed. An in-crate fixture test was added but not compiled during release work. The native ABI still discards per-effect owner when dequeuing, and commands without a mounted action origin cannot obtain this action-origin custody; picker access remains gated.


## Scheduler effect publication identity

Each scheduler-owned outbox effect now retains the sequence and attempt from the same paid TypedOperationResultToken that provides its instance, operation and generation; independent effects carry no issuance. The original size-based outbox custody accounting uses the new structure size. A neutral fixture, extracted actual-accessor Rust harness and producer source checks pass, and modified sources parse. An in-crate fixture regression was added but not compiled during release work. This is only internal scheduler custody: the reactor still strips OwnedHostEffect when returning a plain ABI effect, so it is not a host-authenticated chooser receipt and native picker access remains denied.

## Parked range scheduler-binding red

The neutral `🧪️native-range-scheduler-binding.json` distinguishes a scheduler-issued registration for the exact request, operation, generation, instance, publication sequence and attempt from a guest-asserted live tuple. It includes a genuine positive and negatives for no registration, another live operation, another request, sequence, attempt and cancellation. The source-aware `🧪️native-range-scheduler-binding.py` validates the fixture and intentionally reports red against the live code: `RetainedRegistryScope::issue_range` constructs an `OriginalOpenIdentity` and places a plain `Effect::CurrentByteRange` in the per-instance original-ingress queue. The scheduler's sequence and attempt are taken from `TypedOperationResultToken` only when a paid typed-operation result emits an effect into `typed_effect_outbox`. These paths have no request binding between them. The red is a structural source check, not an end-to-end scheduler test.

An in-crate regression now asserts that neither an independent range with a matching claimed operation nor a mounted range lacking issuance can produce `mounted_publication_identity`. The extracted actual-accessor and scheduler-publication harness passed, but the new in-crate regression and a full native build were not run.

A connected increment must arrange for the exact parked request identity to be associated at the scheduler's actual operation-owned issuance boundary, retain that association through reactor and ProgramBridge, and match the live operation/window witness before and after the conservative current-document query and bounded storage delivery. The existing paid publication sequence/attempt must be authenticated at that boundary, not copied from the guest. The current WIT plain effect has no such per-request receipt; this change adds no wire variant or storage access, and the typed unavailable refusal stays in force.

## Pending-range registration

The original request registry now constructs a private `CurrentRangeRegistration` only from a live single-completion range slot. It retains the original registry, instance, request and epoch; revalidation requires the same live sender and all four identity fields. The existing `current_range_pending_instance` completion-routing path uses the registration and rechecks it, retaining its original behavior while rejecting a slot removed between capture and lookup. This is a request-lifecycle identity, not proof of the scheduler operation or permission to read storage.

A neutral JSON fixture drives an in-crate regression that calls the real `issue_range`, checks an unknown request and a foreign registry, and confirms completion invalidates the registration. The in-crate test was authored but not compiled. The lightweight extracted production `issue_range` and registration-method Rust harness passed, including colliding numeric request IDs in two distinct registries and removal of the live sender. It uses type-shaped registry and sender stubs and is not an end-to-end scheduler or mounted-host test. The separate scheduler-binding check remains intentionally red; no WIT or range-read behavior changed.

## Native retained SBRP terminal audit

Block shared export now emits typed lane 9 containing `retained-byte-range-v1` with a canonical revision, `semio-blob:` URL, decimal offset and length. Native has no `retainedByteRangeTransport` negotiation. Its Shell command dispatch can capture a mounted operation/window but the result is flattened; ordinary `DownloadMediaExport` goes to the whole-buffer media export. `background-settle` observes lane 9 as terminal and closes live operation custody before publication, and `wasm-program-exchange/🧾️settlements::observe` closes lane 9 then skips it because only lanes 10 and 11 produce settlements. `OperationPublication` retains an optional operation number but drops the typed token generation/sequence/attempt.

The full current-byte query methods and scoped binding have no production callers; `NativeRetainedZipPlan` is likewise a reusable library with no product caller. They do not prove SBRP result ownership or supply a destination. A connected host-only sink needs an owned terminal handoff captured while the issued mounted operation and exact typed lane 9 token are still correlated, a revocable window/activation owner carried across Shell checkout, safe publication of query turns, fresh identity and URL receipts before each bounded scoped read and before delivery, and a cancellable staged file transaction for the selected destination. Guest URL/revision or the flattened effect cannot establish those authorities. No new negotiation or storage read was enabled.

## Lane-9 handoff and scoped query producer

The background publisher now captures the exact typed lane-9 page and a bounded revocable mounted operation/window witness atomically before closing operation custody. Cancellation, later terminal, owner retirement, resync, duplicate terminal and window replacement revoke the handoff. The unchanged page crosses the pool, native program exchange and ProgramBridge, which revalidates the owning activation. The Shell pump revalidates again and reports delivery unavailable while no sink is mounted; no capability is negotiated and no byte storage is read. Query and foreground lanes do not mint a handoff.

Native retained query registration now reserves and binds the exact handoff before actor submission. The Shell accepts only a matching single response and revalidates after committing its publication before delivery; unrelated or stale responses fail closed. The extracted actual custody and background publisher Rust harness passed its neutral fixture with token, cancellation, revocation and duplicate cases. The extracted actual query registry Rust harness passed bound request, owner, extra-effect, replay and revocation cases using a type-shaped bridge stub; the real custody is tested separately. These are not full crate or mounted-shell builds. No SBRP staging or destination transaction is yet connected.

The Shell now also parses the exact lane-9 descriptor against `RetainedBytePlan`: the existing neutral range fixture drives an in-crate regression for canonical root/revision, decimal interval and extent; malformed data is rejected before the unavailable-delivery path. The parser source passed Rust parse-only checking, but its in-crate test has not run. The source-backed query harness now uses a separate neutral request/owner/replay fixture and passed.

`ByteTreeReader::range` prunes non-intersecting branches and can provide 65536-byte bounded windows. It does not itself enforce the mounted handoff or current actor snapshot. `NativeDownloadSink` provides staged exact writes and a final `fs::rename`, with Windows replacement behavior unverified. A save task must also return or publish the complete rare query fallback `ExchangeOutcome` rather than drop ordinary fields; this handoff is not yet implemented.

The producer now parses the exact retained page itself and allows a query payload only for `identity` or the canonical URL in that page; its scope binder is crate-private and the ProgramBridge requires a real active native generation lease. This adds a native ProgramBridge dependency on the existing archive owner. The compare-before-write lock edge is present; its official metadata validation is queued behind the release workload.

The shared browser retained-range fixture test was attempted through `repo test-file`, but after snapshot capture it waited for nested capacity and was cancelled to release the reservation; it never ran. Independent actor committed-state proof and a serialized final commit remain necessary before the unsupported-delivery branch may admit storage.

Official `repo cargo --store=shared --configuration=prototype -- metadata --format-version 1` validation of the final ProgramBridge-to-native-archive edge passed with launcher `--locked` after capacity admission. It did not compile Rust.
