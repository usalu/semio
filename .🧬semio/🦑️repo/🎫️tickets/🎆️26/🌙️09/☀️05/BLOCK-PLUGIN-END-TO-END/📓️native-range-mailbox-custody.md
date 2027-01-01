# Native range mailbox custody

The generic renderer queue is not yet a safe final owner for the paid native range. In `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/📦️kernel-runtime/📬️kernel-replay-client/🦀️.rs`, `KernelClient::exchange_events` accepts a raw `Event`, converts it with `QueuedKernelEvent::try_from_events`, and puts the request in `KernelFuture`. The generic completed event only records request ID and result bytes; it does not bind the original revision, positive range lease, host Source or guest custody.

`KernelFuture::poll` keeps a rejected/full queue submission in `request: Some` for a retry. Its `Drop` only marks the response slot abandoned after the request was accepted (`request.is_none()`); a future dropped while still holding its request drops that owner normally. Consequently, directly moving a Source-funded resident range into this future would lose controlled retirement on cancellation or queue backpressure. Admission also needs a paid transfer receipt and a route to the exact original guest request; neither follows from moving a `Vec<u8>` into the generic queue.

The Shell revalidated-body redemption already requires the positive lease and matching actual host Source effect; it intentionally stops at a resident destination. The separate shard lane has an in-process `ThreadTransport::send_now(Vec<u8>)` ownership move and is preparing an owned encoded-frame seam. Its payload is still an original-range outcome, not authenticated renderer admission or mailbox completion. Guest Source receipt and host Source custody remain distinct.

The next route must hold the revalidated lease and the paid resident body until a bounded mailbox slot is positively reserved for the exact actor, request and revision. A failed or canceled reservation must return the same resident owner to its existing paid cleanup path. Only a paid transfer/retirement receipt for the exact allocation may discharge that owner; acceptance and delivery must remain one-shot. The guest-origin receipt and physical transport must be bound to the same original operation before a completed event is admitted. Existing generic `exchange_events` is not that receipt.

Source inspection only; no Rust build or mounted delivery was run. Existing refusal remains active.

## Queue reservation follow-up

`KernelRequestQueue::try_push` in `📡️kernel-protocol/📥️lifted/🏊️kernel-pool/🦀️.rs` already returns the exact request and response slot on full queue, shutdown, lock contention or unavailable credits, and registers a retry wake where possible. Retrying in a resident caller is ownership-preserving before acceptance. A standalone counter or another readiness object would not establish transfer of the Source-funded allocation.

At the other side, `🧊️renderer/📦️kernel-runtime/🏊️kernel-pool/🚀️turn-dispatch-and-pool-runner/🦀️.rs` consumes `KernelRequest::Exchange` by immediately turning `QueuedKernelEvent` into an ordinary event and calling `self.exchange`. That path does not carry the lease or a paid Source-transfer receipt. A safe end-to-end implementation needs a typed queue request that retains the authority and paid owner through rejection, cancellation, dequeue, actor admission and bounded retirement, and a guest-side receipt before the host owner is discharged. The existing generic retry may be used for its fixed slot but must not be interpreted as this receipt.

The shard-owned native frame seam moves its exact encoded allocation across `ThreadTransport` and returns it on refusal; the executor presently decodes and drops that wire owner before pool admission. This is separate from the host response body. No queue production code was changed and no positive route was introduced.

## Typed resident owner boundary

`ShellNativeRangeRevalidated` owns the positive `NativeRangeLease` and the second membership proof in Shell. The still-Source-funded bytes are held by `NativeRangeRecipient` in native archive, whose explicit `retire_step` needs the original Source effect; its `ManuallyDrop` output avoids an uncontrolled Vec drop. The renderer kernel pool currently imports neither this Shell authority nor native archive. Shell already depends on the kernel route, so importing its candidate into the pool would reverse that dependency. Moving only the lease, only the recipient, or a separately asserted identity into an unmounted queue slot would split the real authority from the real paid cleanup owner.

A supported queue-owned state needs a lower-layer opaque authority produced by successful Shell revalidation, with one-shot transfer of the live lease and the actual recipient and handback under the original Source. Its receiving side must issue the real custody receipt before releasing either owner. The current checked host-source witness is not the Shell membership proof and is not a guest transfer receipt. Until that shared contract exists, the bounded queue should continue to refuse this route.

## Actor membership receipt

The pool now exposes an opaque `NativeRangeLeaseIdentity`, containing the non-reused slot generation without revealing its ticket. ProgramBridge constructs `NativeRangeMembershipReceipt` only after `read_native_range_membership` returns the matched actor answer and a fresh positive lease and checkout-fence check. The receipt contains that exact lease identity and observed byte identity; its match method checks the same still-live lease. Shell retains this receipt in its authorization and checks it again during second-query revalidation and body authorization. The revalidated owner exposes a borrowed second receipt. This is actor membership evidence, not a guest Source receipt, paid queue transfer, or delivery permission.

The neutral `native-range-membership-identity.json` fixture covers same identity, reused slot and different slot. A Rust fixture law is authored but has not been run or compiled. Independent fixture checks passed with Python tuple equality (run 20270101T095113304Z-58423-j3zffd) and lodash `isEqual` (run 20270101T095137505Z-58802-idw5rd); Ajv checked fixture structure (run 20270101T095131938Z-58691-ax1bn0). These checks do not establish Rust build or mounted behavior.

## Borrowed resident response envelope

`ProgramBridge/native-range-response.rs` adds an unmounted fixed-size reservation borrowing the real lease, actor membership receipt, host witness, completed archive recipient and handback. It checks matching lease, actual Source effect, byte URL and interval, exact length and revision; it pays and reports fixed reservation work. The recipient stays in its original paid owner, and refusal, insufficient grant or dropping the reservation releases only borrows. A fresh check verifies the same private body identity and live authority. It offers no byte extraction, actor event, queue slot, or transfer receipt.

This receipt alone does not establish that the actor membership query occurred after this body completed. Shell’s existing revalidation state retains that ordering; the new envelope must not be used as an independent publication permit. A future owned queue route needs both that ordering proof and a paid actor recipient receipt. The language-neutral five-case gate fixture passed lodash and Ajv independently (run 20270101T095845309Z-67362-m1afhw). A Rust fixture law is authored; no Rust compile or native test ran.

## Settled acknowledgement projection

`KernelPoolState::project_settled_native_range` now borrows the runtime’s opaque `SettledNativeRangeAcknowledgement`. Both accessors must confirm actual settlement. The pool scans for exactly one pending staged packet matching the actor checkout, Source operation/generation/epoch and receiving sequence, mounted request/operation/generation/revision, current instance actor, and live activation witness. Only that slot enters `PositiveAwaitingReturn`; a duplicate or mismatch changes nothing. Reusing the token cannot advance the same slot again. The existing independently validated ordinary actor turn return must follow before `PositiveReady` can be leased. The runtime token currently has a testkit-only issuer; no production call site or positive release was enabled.

`native-range-projection.json` and a Rust slot law cover exact and mismatched identities, replay, and wrong generation/epoch before the true turn return. The independent lodash/Ajv fixture check passed run 20270101T100414967Z-74079-9udtuv. The Rust law and the runtime-to-pool integration are uncompiled and unrun; the numeric fixture does not test the actual runtime token or staged packet revision. The caller must project before the corresponding return observer, otherwise the observer ignores the still-pending slot.

## Testkit prepared-offer staging

`KernelPoolState::stage_test_native_range` is test/testkit only. It quotes the fixed pool slot, owner moves, source validation and bounded scans, then requires the actual retained receive’s `matches_prepared_offer` under the same Source effect before using the existing actor/operation/duplicate-checked pool insertion. The exact raw frame and prepared acknowledgement stay with the runtime receive owner. Insufficient grant leaves the offer untouched; insertion refusal restores the same offer to its resident slot and returns paid progress. It does not apply the acknowledgement or release the actor.

The neutral `native-range-stage.json` and Rust slot law cover offered-owner retention when the bounded slot cannot admit the packet. Lodash and Ajv independently checked the fixture in run 20270101T100851911Z-79810-suu5dc. The Rust law and actual prepared-offer Source/checkout integration remain uncompiled and unrun; the fixture is not evidence that the full runtime path has executed.

## Body-before-query receipt binding

ProgramBridge now captures an opaque body challenge from the actual completed recipient proof and the same live lease before starting the second actor membership query. The query receipt records that challenge’s private body lineage only after the actor returns the expected identity. Shell carries the challenge through the detached query, and both Shell revalidation and the resident response envelope require a fresh proof of that same body. A first-query receipt or a different/replaced body is refused. This addresses the ordering gap noted above, but the challenge remains inline in the existing Shell query task and is not an actor response recipient, paid queue transfer, or delivery permit.

The expanded neutral reservation fixture passed lodash and Ajv in run 20270101T101508299Z-87686-j1zc26. The Rust fixture law is authored but uncompiled; actual query execution, cancellation, Source accounting and mailbox crossing remain unverified. No production response was enabled.

## Actual original host page reservation

`NativeRangeResidentEnvelope::reserve_host_page_return` now rechecks the completed body, challenged actor membership receipt, live lease and host witness under the actual host `StepContext` Source effect, pays the bounded validation, and enters the existing `OriginalJobPageReturnRegistry::reserve`. That registry reserves a fixed return slot and a genuine source loan, and its own drop path returns a canceled reservation. The reservation belongs to the host Source; it does not bind or admit a guest actor, publish the body, or establish a mailbox receipt. The original response remains in its recipient.

`OriginalJobPageReservation::publish_last` accepts only `RetainedJobPayload` carrying the current original payload ledger. The existing completed range lives in `NativeRangeRecipient` as a separately funded Vec; the borrowed body proof exposes no bytes or `RetainedJobPayload`. A further bounded, paid source-preserving copy or native producer integration is needed before that page reservation can transport response data, followed by a genuine actor Source receive receipt.

The neutral page-reservation gate fixture passed lodash and Ajv in run 20270101T102146539Z-96116-sdlapy. The Rust fixture law is authored but uncompiled, and neither real registry admission nor cancellation was exercised through this new envelope. No production response was enabled.

## Incremental host payload copy

The archive completed-body proof can now lend an at-most-256-byte fragment only against its actual original Source effect, charging bounded read work. The borrow is used synchronously and is not retained by an async task. `NativeRangeResidentEnvelope::begin_host_copy` pays a resident cursor bound to the exact body identity, original payload ledger and builder address. `copy_host_page_step` rechecks the authority and Source, borrows a bounded fragment, records its work, and uses the real `RetainedPayloadBuilder::append_original` and receipt accounting. The cursor advances by the actual copied byte count and the builder seals only after the exact length. A fixed cursor supports controlled retirement. No page is published and no guest receipt is claimed.

Builder admission now requires `is_pristine_original()`, which checks its private pending, incoming and reserved page states as well as an empty initialized payload. The caller must retain that builder exclusively between copy turns: address, ledger and length checks do not prove that a same-address, same-length mutation never occurred. The staged pages therefore are not a standalone transferable provenance receipt until exclusive builder custody or bounded re-verification is added.

Fragment geometry and cursor fixtures passed independent Node Buffer/lodash/Ajv checks in run 20270101T102734581Z-3616-xzlu0p. Rust fixture laws, builder-pristine test, real Source copy, cancellation/retirement and native compilation have not run. The path remains unmounted and guest publication stays closed.

## Exclusive host-copy transaction

`NativeRangeHostTransaction` now privately owns its original payload builder and copy cursor; the former caller-supplied builder entry points are private. Paid admission checks the same current envelope and records the real host Source. Each advance borrows the envelope synchronously for that turn, initializes or advances the private builder, and keeps no body borrow across turns. Moving the resident transaction after cursor birth changes the builder address and causes the existing identity check to refuse further copying; controlled close remains available. The sealed payload is not exposed or published.

`close_step` checks the same Source and performs separately paid closing-marker, cursor and builder retirement steps. The transaction reports retirement readiness only after controlled close. Actual payload page transfer and guest actor receipt remain separate and unimplemented.

The neutral transaction gate fixture passed lodash and Ajv in run 20270101T103412270Z-11885-nt6ntv. The Rust law and the actual admission, copy, move refusal, cancellation and close have not been compiled or run. The fixture does not establish those runtime behaviors.

## Host registry adoption

`NativeRangeHostTransaction<N>` now privately retains its real `OriginalJobPageReservation<N>`. Reservation admission requires the same original host Source, an open transaction, an exact sealed payload, the same challenged body identity, original builder address, ledger and byte length; the envelope rechecks live membership and the host witness before the existing registry accepts the reservation. Retry keeps the same owner. No page is moved or exposed.

On controlled close the transaction first moves any reservation under its original Source effect into a vacant caller-owned return slot. The caller must return and settle that registry loan using the existing registry lifecycle; the transaction then retires its cursor and builder. An occupied return slot refuses without discarding either owner. The transaction becoming empty does not certify that the returned registry loan has been settled.

The bounded split is intentional: `publish_last` can move a page into a registry-owned pending transfer before handing out a supplied page, and the exact return/retirement of that page is not yet attached to this transaction. Actor-facing publication stays closed. The neutral admission gate passed lodash/Ajv run 20270101T104052698Z-20368-h16q9h; actual registry adoption, cancellation and Rust compilation remain unverified.

## One original host page publication

`NativeRangeHostTransaction::publish_host_page` now performs one real `OriginalJobPageReservation::publish_last` transfer from its exclusively held sealed builder to its own private `OriginalSuppliedJobPage`. Before starting, it checks the exact body, builder, payload ledger, Source and matching ready registry; every attempt revalidates the live challenged envelope and pays the fixed host authority check. A paid one-shot marker separates copy from publication, and repeated calls retain the actual reservation and pending page owner. The transaction does not expose page bytes or send an actor event. This publishes one last host page, not a complete multi-page response.

Controlled close returns any supplied page and its reservation separately into vacant caller-owned slots under the same Source before retiring the cursor and builder. The caller must return the page and settle its registry loan using the existing registry lifecycle; transaction emptiness is not a registry settlement receipt. Pending transfer, refusal, cancellation and receipt failure preserve the resident owners for this close path.

The neutral publication gate passed lodash/Ajv run 20270101T105328709Z-36361-ian4e3. The Rust law and actual `publish_last`, pending-transfer recovery, cancellation and registry settlement have not been compiled or run. The path remains unmounted and actor publication stays closed.

## Incremental host page geometry

One `OriginalJobPageReservation` is consumed when `publish_last` issues its supplied page; it cannot safely be reused for another page. The exclusive host transaction now supports a separately paid geometry cursor over its actual sealed builder. Each Source effect emits at most one opaque page index, forward offset and length, checks bounded page count and total coverage, and keeps all page bytes and owners private. An extent can be rechecked only against the same live lease, body, Source and builder; publication or close invalidates it. Controlled close retires the geometry cursor before the copy cursor and builder.

This is metadata traversal, not multi-page publication or an actor receive receipt. The original builder permits up to 256 pages and small grants may create more than four for a 64 KiB range, so no four-page assumption is made. The neutral geometry fixture passed lodash/Ajv run 20270101T112821389Z-74065-odv4u2. Rust compilation and real Source/cancellation tests were not run as requested; no guest route was enabled.
