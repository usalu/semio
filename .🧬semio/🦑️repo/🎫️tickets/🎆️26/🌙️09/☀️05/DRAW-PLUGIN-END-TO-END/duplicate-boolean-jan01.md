# Duplicate reference ownership: retained owner prerequisite and Boolean residual

The mounted native DuplicateLayer does not use the cold model clone directly. Its owned candidate copies the subtree and `🔨️modules/🏠️host/🧰️owned/🔏️digest/🪞️duplicate-rewrite/🦀️.rs` rewrites IDs with a resumable cursor. Before this change, the second pass rewrote only Boolean operands; internal text path and mask IDs retained original references, unlike the cold Rust clone and the corrected TypeScript twin.

The cursor now enumerates the optional mask source, text path source, and Boolean operands for each node. It uses the existing internal-subtree search, identity lookup, paged transfer, displaced-value retirement, fuel and cancellation handling. On return from a child it retains the parent reference frontier, avoiding repeated mask rewrites. External IDs remain untouched. Existing DuplicateLayer event payload and schema are unchanged.

Production path: `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🔨️modules/🏠️host/🧰️owned/🔏️digest/🪞️duplicate-rewrite/🦀️.rs`.

The actual owned-versus-cold Rust parity test was added to `🔨️modules/🏠️host/🧰️owned/🧪️tests/🔬️retained-mutation-authority/🪞️duplicate-laws/🦀️.rs`, using the shared identity reference fixture. It was not run. The existing native-owner Bun suite passed 22 tests / 402 assertions, including source-contract and independent SQLite checks; this does not execute the Rust cursor.

## Cross-root Boolean residual

`duplicate-cross-root-boolean.json` and `duplicate-cross-root-boolean-oracle.ts` characterize copied sibling, uncopied external, and same-subtree operands against both the actual TS clone and an independent SQLite mapping/rollback oracle. The script passes as a characterization: copied sibling references remain original today, while internal and external references behave as expected. It does not claim the cross-root defect is fixed.

A correct cross-root repair cannot be an implicit rewrite from current document state: replay and redo need the exact original-to-copy facts in the authored operation. Existing DuplicateLayer identity assignments are an exact subtree census, and DrawingLayerPatch has no Boolean-children field. The alternatives are a new ReplaceBooleanOperands mutation appended after all duplicate events, with a paged retained field, exact inverse and snapshot candidate support, or a duplicate batch event carrying one shared reference map. A schema-only edit would bypass the paid native rewrite/candidate owner. The former preserves existing DuplicateLayer events but requires GraphQL/JSON/TS/Rust schemas, sparse diff application, cold inverse, retained decision/inverse, native candidate/rollback, admission limits and replay tests. No broad schema change or silent cross-root workaround was landed in this slice.


## ReplaceBooleanOperands work in progress

The proposed exact event JSON is captured in `replace-boolean-operands.schema.json` in this ticket and validated with Ajv by the oracle. The event has a Boolean layer ID and its complete ordered list of operand IDs. Its inverse must restore the *post-duplicate, pre-repair* operand list, not the pre-duplicate source list. Undo applies repair inverses before deleting copied roots; redo reuses the recorded target IDs.

The TS planner helper `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎛️edit-selection/📋️duplicate/🟦️.ts` now computes these events from exact root assignments. It includes local rewritten operands in any mixed repair, preserves uncopied references, and emits no repair when all references were already handled by subtree cloning. It is not yet wired to dispatch: emitting an unrecognized event would break replay and the mounted native receiver.

The shared neutral fixture `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎛️edit-selection/📋️duplicate/🧪️tests/🧫️fixtures/boolean-roots.json` covers sibling, external, local, mixed local/sibling/external references, and a Boolean selected before its operand. Its focused Bun test passed 3 tests / 35 assertions. The ticket runner uses the actual clone and planner with independent SQLite mapping, repair, inverse and replay, and Ajv wire validation; five cases passed. This is not a native mutation or mounted replay test.

The missing coherent implementation spans the canonical aggregate and leaf in GraphQL/JSON/TS/Rust, Boolean children sparse diff and apply, funded retained decision/inverse and host candidate cloning, mutation digest, native ownership retirement and paid cleanup, Rust duplicate planning, and replay coverage. Native snapshot admission requires all operands to exist and group/Boolean dependencies to be acyclic (`🧬️schema/✅️validation/🦀️.rs`); the new mutation must preserve these invariants under direct authored edits, not just trusted duplicate commands. No incomplete canonical event was registered and mounted behavior is unchanged.


## Cold mutation slice

`🔀️transform/🧬️schema/🧬️mutations/🔀replace-boolean-operands` now owns a JSON Schema, Rust payload/diff/inverse, TS apply/inverse, and a shared fixture. The TS leaf admits targets, verifies every operand exists, rejects group/Boolean cycles, applies an ordered replacement, and captures the original ordered inverse. The Rust cold diff verifies the Boolean target and traverses proposed dependencies to reject missing nodes and cycles; it assumes the incoming snapshot already passed document admission. Its leaf is mounted in `🔀️transform/🦀️.rs`, with direct Rust tests that have not been built or run.

`✳️any/🧬️schema/🔺️diff/🦀️.rs` now includes the `boolean_operands` lane and builder; `🔺️diff/🩹️apply-delta/🦀️.rs` applies, inverts, and composes that lane. JSON Schema, GraphQL, protobuf and TS parse/type surfaces include it. `🔺️diff/🧳️retained/🦀️.rs` explicitly refuses the lane until paged preparation, adoption, retirement and cancellation are implemented. The new field changes the size of `DrawingLayerPatch`; paid copy/capacity grants need revalidation when retained support is implemented.

The shared leaf Bun suite passed 6 tests / 9 expectations, including empty and ordered patch decoding. The ticket Ajv/SQLite runner passed five duplication and five mutation cases, including missing targets, self-cycles and group cycles. These checks do not compile Rust or execute native retained ownership.

The mutation is not registered in the aggregate enum or mounted host. Adding it requires one coordinated batch for aggregate JSON/GraphQL/TS and Rust enum, binary tag 36 and leaf descriptor, codec/source-policy roster, host exhaustive digest handling, paid retained decision/inverse and candidate field work, graph admission under host fuel, and tests. Planner emission remains disabled. No released or mounted cross-root Boolean fix is claimed.


## Retained operand custody stage

`✳️any/🧬️schema/🔺️diff/🧳️retained/🦀️.rs` now mirrors the existing paged path-segment field owner for ordered `PagedList<PagedUtf8>` operands: source-bound funded preparation, work and exchange quotes, handoff into a ready slot, atomic swap into the Boolean layer, original displaced-list retirement, cancellation and recovery routes, and close/terminal accounting. The lane remains refused in `validate` before preparation because the paid graph admission is not present. Thus these branches are staged and not yet reachable by a real accepted Boolean patch. Mixed payload and wrong-target checks also include the new field for when the gate is replaced.

The `boolean-retained-oracle.ts` test first failed on missing owner stages, then passed its source-contract and independent SQLite cancellation/swap ownership law. This does not execute the Rust preparation or prove its Work, cancellation, or memory accounting. Two Rust unit tests were added for the guard and exact retained-owner birth quote but were not run. An attempted read-only rustfmt check was cancelled while waiting for capacity (512 MB requested; machine already over its reserved limit). No Rust parse, compilation or native test result is claimed.

The generic `retained_diff_birth_demand` (`🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🔺️diff/🦀️.rs:106`) quotes `size_of::<D::FragmentApply>()` as retained capacity and includes it in copy demand; `begin_retained_diff` allocates exactly that layout. The added inline receiver is therefore included in the quote, but actual size and progress under the mounted budget are unverified. Next must implement a source-bound, paid, cancellation-safe dependency graph admission, validate exact target and every referenced layer, and detect group/Boolean cycles before replacing the explicit refusal; then execute real low-grant and cancellation ownership tests before aggregate registration or planner emission.


## Borrowed graph overlay stage

The existing `✳️any/🧬️schema/✅️validation/🦀️.rs` paid index/program was refactored to call a common tick-paced graph function. Its optional overlay names the original indexed Boolean slot and borrows an ordered operand list; for that slot only, graph edges come from the overlay. It validates that the slot exists and is Boolean, then uses the existing indexed lookup and graph marks to reject missing operand IDs and group/Boolean cycles. It does not mutate or copy the source document or the operand list. Existing document admission passes `None` and retains its prior path. Each graph traversal requires a fresh/reset paid index because its marks and edge counters are mutated as it progresses.

A Rust direct graph test builds the real scratch index over the committed Boolean document fixture and polls the actual continuation for empty, valid, missing, self-cycle and wrong-target overlays. It is not compiled or run. The two ticket Bun runners pass: the source/custody law and the five-duplicate/five-mutation independent SQLite graph oracle. Those checks do not execute the Rust continuation. A prior rustfmt attempt remained capacity-blocked and was cancelled; no Rust parse, compilation, native paid scheduling or cancellation result is claimed.

This extraction does not yet provide safe two-source retained bindings. The current snapshot admission owns one typed source, whereas retained patch preflight must bind both the exact original/post snapshot and the authored operand list, resolve the exact target slot with the same index, allocate/close the continuation and index under grants, and keep both source owners alive through cancellation. This integration, measured continuation size/budget, graph tests with low grants and cancellation, and retained mutation decision/inverse/digest are still required before replacing the explicit preflight refusal or emitting this event.


## Source binding stage

The graph traversal now resolves its target identity with the original indexed lookup (`graph_for_source`), rather than accepting an unverified caller-provided slot. The existing overlay graph remains unchanged for snapshot admission and the retained Boolean patch remains refused.

`✳️any/🧬️schema/✅️validation/🔗️graph-sources/🦀️.rs` introduces an internal source-binding owner for three exact projections across two original issuers: snapshot, authored target ID, and authored operand list. It verifies the target and operands share an issuer, quotes paid checks and acquires at most one original alias per turn. Its reverse-order close returns each alias to the still-live original source under the existing bound-close API. No raw pointer or static-lifetime extension is introduced by this owner. The caller must close the graph continuation before beginning binding closure, retain both original sources until alias return, and route/recover original-effect replies. The binding owner does not yet enforce continuation closure or own the index/graph; it is not connected to the retained preflight.

An actual Rust source-issuer test was added for zero through three binding frontiers, denied grants, foreign snapshot issuer, mismatched authored issuers and cancellation/close, but has not been compiled or run. The independent Bun/SQLite source-identity and custody law passes; it checks source structure and a relational ownership model, not the Rust owner itself. Both graph and binding Rust files are in the source closure and need compile, finite Work/grant, low-fuel and interruption/recovery tests before use. The indexed graph backing itself must also be authenticated as built from the bound snapshot; allowing an arbitrary independent index would be unsound.


## Authenticated index and scoped continuation stage

`✳️any/🧬️schema/✅️validation/📇️graph-index/🦀️.rs` now stages the existing original-backed ancestry walk and scratch index under an exact snapshot lease. Its quote and source projection checks reject a foreign issuer; its one-use paid claim prevents reusing marks after graph traversal. Its cancellation route closes index and walk before returning or recovering the bound source alias. The source-binding owner now has an unbound recoverable close route in addition to the prior bound-source close.

The source owner and index are composed through `VerifiedGraphSources`: a paid witness holds the original source references and exclusive source-owner borrow, and the graph future borrows both that witness and the claimed index. Safe Rust therefore requires the future to be dropped before either owner closes. Three source alias checks and the witness transition quote 16 Work; the separate authenticated index claim quotes 6 Work, avoiding a single 22-Work operation. These figures are code-level quotes and added unrun Rust assertions, not measured host progress. The continuation itself must still be paid on each poll and allocated/retired by an enclosing source-bound owner.

New actual Rust tests cover foreign issuer rejection, underfunded versus exact 15/16 and 5/6 Work, one-use marks, index cancellation frontiers, graph completion and early cancellation. They have not been compiled or run. The independent Bun/SQLite source/custody oracle passes, but does not execute this Rust code. Source and index owners are internal staged code; retained preflight continues to refuse Boolean operands, and mutation decision/inverse, digest, caller integration, paid continuation allocation/close, capacity measurements and interrupted-reply recovery proof remain open. No mounted fix is claimed.


The 16-Work witness and 6-Work claim are now separate scoped operations; each quotes the physical witness/slot exchange headers. An underfunded claim does not set the one-use flag, and the index source identity check itself is paid. The Rust tests include 15/16 and 5/6 Work cases but remain unrun. The scoped graph function still returns a future without pricing that future’s construction, owned allocation, or eventual retirement; an enclosing paid continuation owner must provide those receipts before this API can be connected. The explicit Boolean retained refusal is unchanged.


## Paid continuation owner stage

`✳️any/🧬️schema/✅️validation/⏱️graph-program/🦀️.rs` now stages an internal pinned continuation owner. It quotes the concrete future layout plus exchange headers and capacity, leaves the input future resident when a grant is denied, and records the actual allocation marker and receipt. Each poll requires one Work and a quoted physical copy budget. The graph program is explicitly cooperative: it uses a no-op waker, and `needs_poll` directs its caller to schedule another paid poll after `Pending`. Closing is a separately funded transition followed by an exact allocation release. The unsafe constructor requires an allocation-free, bounded, non-panicking, self-progressing future with borrowed owners retained until close.

New Rust tests cover denied admission, 0/1 Work polling, pending and completed states, denied release, cancellation after several frontiers, exact capacity/release, and a zero-sized future. A composition test places the actual borrowed graph future into the paid owner, polls to completion or cancellation, and checks its allocation/release receipt before closing the index and original aliases. These Rust tests have not been compiled or run. The Bun/SQLite source and ownership-law oracle passes; it checks an independent relational state model, not native execution.

The continuation owner is not yet a mounted admission cursor. Its returned outcomes still need a durable original-effect reply owner and interruption/recovery proof; an enclosing cursor must hold the source leases and index until the future is closed, pay every poll in separate turns, and retire in the documented order. Actual future size, grant compatibility and precise native receipts remain unmeasured. The retained Boolean patch continues to refuse, and aggregate/planner/publication wiring remains disconnected.


## Durable poll-reply stage

`✳️any/🧬️schema/✅️validation/⏱️graph-program/🦀️.rs` now retains the poll result and the exact original invocation before forwarding its reply. Recovery checks the same invocation and source turn, then forwards the resident result without polling the graph again. Closing is refused while the poll reply is resident. The durable poll quote is 3 Work plus physical route/reply headers; the underlying single graph operation itself remains one Work. The unsafe future contract requires bounded, allocation-free, non-panicking polls and drops with explicit repolling after `Pending`.

A Rust test was added that denies 2 Work, admits 3 Work, retains the first reply across `Pending`, refuses close during the pending receipt, recovers it without another poll, and then completes normally. It has not been compiled or run. The independent Bun/SQLite source/ownership/recovery law passes; this does not execute Rust. A rustfmt-only check was cancelled while waiting for machine capacity, so there is still no Rust parse, compilation or native receipt evidence. Durable construction/admission and close reply recovery, enclosing cursor/source ownership, actual graph continuation size and mounted integration remain open; retained Boolean patches still refuse.


## Durable close-reply stage

`✳️any/🧬️schema/✅️validation/⏱️graph-program/🦀️.rs` now records the exact continuation close/release receipt against the original effect invocation and source turn before forwarding. The owner remains nonterminal while that reply is resident. Recovery authenticates the same original action and forwards the recorded receipt without dropping the future again. Durable close quotes 3 Work and the physical reply/route headers; 2 Work leaves the future in place. The graph composition test now uses the durable close route.

The language-neutral fixture `✳️any/🧬️schema/✅️validation/⏱️graph-program/🧪️tests/🔣️.json` pins the underfunded close, one release, pending nonterminal and recovered terminal behavior. `boolean-retained-oracle.ts` passes an independent SQLite ownership/recovery model. A real Rust test uses a non-zero-sized future with a drop counter, retains the close reply across `Pending`, and checks 2/3 Work and the exact release receipt; it was added but not compiled or run. A read-only rustfmt attempt remained capacity-blocked and was cancelled. No Rust parse, compilation, native allocator or interruption receipt is claimed.

Paid construction/admission reply recovery, enclosing cursor/source ownership, actual graph continuation size and mounted integration remain open. The retained Boolean patch still refuses.


## Resident continuation birth and reply recovery

`✳️any/🧬️schema/✅️validation/⏱️graph-program/🦀️.rs` now includes `PaidGraphBirth`, a staged owner for a preconstructed continuation. It quotes the concrete continuation allocation and resident reply headers, denies an underfunded birth without moving its source, and keeps the allocated continuation in place while the original birth receipt is pending. Recovery authenticates the same original effect invocation, source turn and fixed source-slot address, then forwards the recorded receipt without a second allocation. The resident program cannot be borrowed while its birth reply is pending, and its header can be retired only after the program itself is terminal.

The shared neutral fixture `✳️any/🧬️schema/✅️validation/⏱️graph-program/🧪️tests/🔣️.json` now covers denied 2 versus admitted 3 Work, one allocation, and resident ownership before and after reply recovery. `boolean-retained-oracle.ts` passes an independent SQLite ownership model. A Rust test exercises the actual source-slot, pending birth, recovery, foreign slot rejection, cancellation/close, and terminal header retirement; it has not been compiled or run. The test-first oracle failed before the source stage existed and passes now, but source inspection and SQLite do not establish native receipt correctness.

The enclosing owner must keep the original `Option<F>` at a fixed address until terminal and retain the graph source/index aliases until the resident program is closed. This stage accepts an already constructed future; the prior scoped graph function still needs a funded, recoverable future-construction transaction. Actual future size, source/index composition, mounted scheduling and Rust interruption/recovery tests remain open. The retained Boolean patch continues to refuse.


## Paid scoped future construction

`✳️any/🧬️schema/✅️validation/📇️graph-index/🦀️.rs` and `.../🔗️graph-sources/🦀️.rs` now quote the concrete scoped graph future and its output exchange headers before constructing it. The quote uses the same private future constructor and an authenticated, read-only index layout view; it does not lend a runnable index view. The separately paid index claim and future construction quote 7 Work after the 16-Work source witness. A 6-Work construction denial leaves the one-use index unclaimed. The source binding and index borrow remain held by the returned future.

The shared neutral fixture `.../⏱️graph-program/🧪️tests/🔣️.json` pins denied 6 versus admitted 7 Work and index claim disposition. The independent Bun/SQLite law passes. A Rust composition test was extended to check the actual denied construction and the existing graph lifecycle; it remains uncompiled and unrun. There is no native grant/receipt evidence.

The scoped future is still returned as an ordinary value: interruption between construction and the caller placing it into the fixed source slot has no durable original-effect receipt. Its opaque, borrowed future type also requires a stable pinned owner for the source/index/future relationship across mounted turns. The resident `PaidGraphBirth` cannot solve either issue by itself because its source must already exist in a stable slot. A recoverable construction handoff and pinned enclosing owner remain necessary before retained preflight may accept the patch; the explicit refusal is unchanged.


The scoped construction quote now explicitly requires two physical items, one each for the index claim and future exchange. A one-item grant refuses before the index is claimed; the neutral fixture and SQLite law cover this alongside the 6/7 Work boundary. The corresponding Rust composition test is unrun.


### Durable index claim prerequisite

The graph index now records a one-use claim under the original invocation and exact bound snapshot before lending slots. A pending claim receipt can only be recovered through its original route and source; close refuses while that receipt is outstanding. Denied admission at Work 7 changes no state; the claim costs Work 8, and a settled index lends once at Work 6. Future construction remains a separate Work 7 / two-item operation (lend plus future construction). The graph-source owner uses that settled lend and retains the explicit mounted Boolean refusal.

The shared graph-program fixture contains the claim boundary and SQLite models the interrupted reply and repeated-claim law. The lightweight `boolean-retained-oracle.ts` passed. The focused Rust source tests cover denied work, interrupted receipt, cancellation refusal and one-use lend, but were not run: native verification remains queued under the existing shared capacity policy.

This is an independently testable prerequisite, not a durable future handoff: the borrowed slots and constructed future still need a stable owner spanning turns and recoverable construction before mounted admission can be enabled.

Changed paths for this prerequisite:

- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/✅️validation/📇️graph-index/🦀️.rs`
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/✅️validation/🔗️graph-sources/🦀️.rs`
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/✅️validation/⏱️graph-program/🧪️tests/🔣️.json`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/boolean-retained-oracle.ts`


### Recoverable resident retirement prerequisite

The terminal `PaidGraphBirth` header previously disappeared before its completion reply was recoverable. Its final transition now retains the original invocation route, source-slot address and reply after removing the terminal resident, and recovery forwards the recorded receipt without a second removal. It rejects resident use and is not terminal while that reply is pending. Work 2 refuses without change; Work 3 records the route, retirement and reply. The existing safety obligation that the future source slot stay at the same address remains; this change does not establish a stable source/index owner for construction.

The shared fixture and SQLite oracle exercise denied work, interrupted completion, matching source and one-time finish; the Bun oracle passed after the source assertion first failed. Rust test coverage was added but remains unrun under the shared native queue. The mounted retained Boolean refusal remains.

Changed paths: `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/✅️validation/⏱️graph-program/🦀️.rs`, `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/✅️validation/⏱️graph-program/🧪️tests/🔣️.json`, and `boolean-retained-oracle.ts` in this ticket.

### Stable construction owner: exact remaining boundary

`✅️validation/🔗️graph-sources/🦀️.rs` `scoped_graph` line 14 returns an anonymous future borrowing both `GraphSourceBindings` and `index::Slots`; `VerifiedGraphSources::graph` line 88 lends the index exactly once and then returns that future and its progress. `📇️graph-index/🦀️.rs` `lend` line 59 sets `claim_lent` before the caller can hold the future in a durable resident. `⏱️graph-program/🦀️.rs` `PaidGraphBirth::birth_into` line 100 only accepts an already constructed `Option<F>` and requires that caller-owned source address and all future borrows stay valid. A dropped or denied placement after the lend cannot replay the lend.

A pinned `Option<F>` wrapper alone does not solve this: its future still borrows independently movable source/index owners; building a future into it is another effect whose receipt and failure must be recoverable. A sound integrated owner must pin and retain the authenticated source/index owners before lending, reserve the exact future layout and slot before the one-shot lend, construct directly into resident storage under the original invocation, and preserve both owner and receipt until recovery. The future must close before index/source retirement. The opaque async return type and its borrowing relationship require either an owner-local async composition that owns those objects for its entire pinned lifetime, or a separately justified and fully funded erased-future owner with a proven lifetime/retirement invariant. Neither is supplied by the existing isolated source-slot driver.

The shared Rust reply test driver (`🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/🧪️testing/🦀️.rs`) requires reply `T: 'static`; a borrowed slot owner cannot be returned as a reply there. A real integration test needs a resident enclosing driver and scalar receipts, not an artificial lifetime extension. No standalone pin wrapper or incomplete mounted wiring was added. Existing refusal remains; native verification was not launched.

### Existing resident continuation and key interfaces

The closest owned coroutine is `🧰️framework/🔨️modules/📡️replication/🔗️causal/🔀️transition/🔁️fold/🦀️.rs`: `HistoryFoldJob::new` (lines 273–297) accepts `FnOnce(HistoryFoldControl) -> F`, immediately creates `Box::pin(runner(...))`, and stores `Pin<Box<dyn Future + Send + 'a>>`. Polls lend the current original effect at lines 303–322; controlled close quotes the erased future's actual `size_of_val` at lines 436–448 and drops it at line 399 after its retirement queue empties. Its companion test at `🧰️framework/🔨️modules/📡️replication/🔗️causal/🔀️transition/🧪️tests/🥣️companion/🔬️unit/🦀️.rs:644` moves an Arc of inputs into the coroutine, proving that compiler-owned input and internal borrowed awaits can coexist in one pinned future. This constructor does not receive an authenticated source/index key, reserve a future allocation under the original effect, or store a recoverable construction receipt. It cannot simply be substituted for Draw's bounded one-shot birth.

The closest key/source owner is `🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/📦️original-slot/🦀️.rs:117`: `RetainedOriginalSlotKey` contains issuance and generation; the slot at line 121 owns the original and prevents exclusive writes while source readers exist. `transform_original` at line 149 is a synchronous `FnOnce(Option<T>) -> (Option<T>, R)` on pre-admitted ownership, with generation advancement. It cannot return a future borrowing its by-value input and cannot itself retain a self-referential graph. `OriginalJobContinuation` in `🧰️framework/🔨️modules/🧵️job/📬️outcome/⏸️continuation/📦️capsule/🦀️.rs:23` owns return/error and close frames, not a resumable user future.

A feasible new Draw owner combines these ideas without copying their unfunded construction: an authenticated resident owns the original source aliases, index and exact source/index generation tokens. Its original-effect creation route reserves a concrete coroutine layout and resident receipt first. A single infallible, fully admitted closure then transfers those owners into an `async move` coroutine; after pinning, that coroutine can lend its own resident index and await the graph internally. The original owner stores the resident future and the invocation/key/receipt before acknowledgement, so a recover call returns the same receipt without a second lend. Cancellation must close the future and all captured aliases/index through their paid retirement protocols before source keys are released. Layout quoting, fallible allocation and cleanup of captured owned sources must be resolved before production wiring; the plain HistoryFold constructor is not a suitable funded entry point.

The ticket-only prototype `boolean-construction.ts` and neutral fixture `boolean-construction.json` model just the independent fixed-state claim/acknowledgement law. `boolean-construction-oracle.ts` compares each step with SQLite conditional updates: mismatched keys, insufficient Work or capacity, repeated creation, mismatched recovery, and close before acknowledgement leave custody unchanged; matching recovery does not claim twice. It passed via `repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/boolean-construction-oracle.ts'`. This model does not allocate, execute or retire a Rust future; its close transition only represents the post-retirement state and proves no production integration. Native compilation was not launched and the mounted refusal remains.

### Flattening a shared nested Boolean

In the mounted region job, flattening `target` previously retained a directly shared Boolean `middle` referenced by `external`, but deleted `middle`'s own nested Boolean and paths as if they were exclusive operands. That leaves the surviving Boolean graph with dangling layer IDs and can make the resulting edit invalid. `shared_reachable` now follows each surviving Boolean's references transitively before the existing deletion pass, while exclusive operands are still removed. The shared fixture has two nested Boolean levels, an external user and an exclusive path; the existing real region-work test harness exercises the command and asserts the resulting IDs and references.

Changed production/test paths: `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs`, `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎛️edit-selection/🧵️region-job/🧪️tests/🔬️unit/🦀️.rs`, and `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎛️edit-selection/🧵️region-job/🧪️tests/🧫️fixtures/♻️shared.json`. The ticket oracle `boolean-flatten-oracle.ts` independently computes graph reachability with SQLite; it passed via Bun after its source-presence assertion failed before the patch. It validates the fixture and expected reachability, not execution of Rust. The Rust region-work test is added but unrun because the shared native queue remains active.

The bounded constructor search found no framework file combining a future with `RetainedAllocationEffect` and a paid allocation except HistoryFold's unfunded `Box::pin`, so mounted retained Boolean admission remains explicitly refused. This fix addresses transitive Boolean references, not other potential consumers such as masks or text paths.

The same fixture also flattens the externally referenced Boolean itself: since it becomes a path, traversal stops at that selected node and its former exclusive children are removed. SQLite passed both graph cases; Rust execution remains pending.

### Boolean plus path selection is hidden from the inspector

A same-parent selection containing an existing Boolean and an ordinary path has a valid command and preview implementation, but the mounted inspector cannot offer it. In `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️properties/🎬️actions/🦀️.rs:45`, `geometric` is true only when every selected node is a shape or path; line 91 uses that same flag to gate `combineBoolean`. `✏️editor/📌️panels/🔍️properties/🦀️.rs:717` omits the entire Boolean preview/apply section if this check fails.

By contrast `✏️editor/🎮️commands/🔀️combine-boolean/🦀️.rs:18` accepts Boolean, path and shape operands subject to ordinary visibility, parent and distinctness checks; `✏️editor/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs:99` and line 125 recursively handle nested Boolean operands in the preview. The executable ticket input `boolean-mixed-repro.ts` calls the actual TS selection-action helper with the Rust-derived mixed-selection state and prints `mixed Boolean/path inspector eligibility currently false; shape/path control true`. It also checks the relevant native source branches. This is a component-independent witness, not a native mounted execution. Existing Bun action tests passed (3 tests, 109 assertions), but lack this mixed-selection case; native work was not started.

A narrow fix needs a distinct Boolean-combine eligibility property in the shared selection contract and Rust/TS action implementations, rather than broadening `geometric`, which also controls offset/join/path commands. Derive it from eligible Boolean/path/shape operands and validate the same nonempty-geometry and selection constraints as the planner; add neutral mixed and locked/hidden/parent cases to the existing action fixture, plus a native inspector/preview regression. Trace layers require separate scrutiny: the command accepts Trace, but region preview's `path_segments` currently admits only shapes and paths. No production edits were made in this audit.

### Mixed Boolean selection fix

The previous subsection records the pre-fix state. The action schema and Rust/TS selection APIs now have a separate `booleanCombinable`/`boolean_combinable` eligibility flag for shapes, paths and existing Booleans. The `combineBoolean` inspector section uses that flag plus its existing complete, visibility, lock, parent and count checks; path-only `geometric` gates remain unchanged. Trace remains excluded because the current preview cannot consume it. This change only opens the existing preview/apply route; it does not change retained mutation admission.

Shared region-action fixtures now cover Boolean/path, two Booleans, different parents, locked, hidden and unsupported layers. The Bun tests execute the real TS helper and independently evaluate the Boolean gate with SQLite: 4 action/menu tests and 329 assertions passed. The updated ticket reproducer also passes. Rust tests now exercise actual bilingual inspector projection, mixed preview construction and the existing combine planner, but were not run because the native queue belongs to the parent.

Production and test paths below are relative to `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/`:

- `✏️editor/📌️panels/🔍️properties/🎬️actions/🧬️schema/🔣️.json`
- `✏️editor/📌️panels/🔍️properties/🎬️actions/🦀️.rs`
- `✏️editor/📌️panels/🔍️properties/🎬️actions/🟦️.ts`
- `✏️editor/📌️panels/🔍️properties/🎬️actions/🧪️tests/🧫️fixtures/🔣️.json`
- `✏️editor/📌️panels/🔍️properties/🎬️actions/🧪️tests/🟦️.ts`
- `✏️editor/📌️panels/🔍️properties/🎬️actions/🧪️tests/🖱️menu/🦀️.rs`
- `✏️editor/📌️panels/🔍️properties/🧪️tests/🎛️selection/🦀️.rs`
- `✏️editor/🎮️commands/🎛️edit-selection/🧵️region-job/🧪️tests/🔬️unit/🦀️.rs`
