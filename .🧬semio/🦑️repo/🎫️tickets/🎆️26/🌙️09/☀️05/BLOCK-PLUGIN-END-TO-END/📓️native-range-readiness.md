# Native executor range readiness

The native shard executor now signals the shared outcome sink once a captured range frame is parked. The notification and ordinary outcome queue use the same condition-variable mutex. A producer can publish before or during a wait. Repeated range notifications coalesce into one scan request, and the existing ordinary outcome paths leave that request pending.

The renderer runtime can use the separate wait_for_turn_or_range API without decoding or taking ownership of the parked wire. The caller must scan eligible exact shard slots and use the exclusive checkout. The wake grants no authority and changes no actor ledger. The native integration fixture now relies on this API to discover the real executor capture instead of polling in 10 ms intervals.

The neutral fixture and independent Node EventEmitter/Ajv replay cover five cases, including queued and delayed notifications, coalescing, a timeout and a legacy ordinary drain that preserves the range wake. Managed run 20270101T102328279Z-98077-7055f2 passed. Tree-sitter parsed the changed executor, fixture and renderer files in run 20270101T102328278Z-98076-o03sxr. Rust compilation and the executor integration test remain unverified.

The capture is still guarded by the explicit testkit. The production kernel pool must retain the issued actor turn and run the actual caller-funded receipt before resuming the actor. Managed Pages candidate session 44527 remains queued for 1,792 MB of headroom. The previously installed browser proof remains available.

## Unadmitted-frame refusal

The explicit native testkit now supports a funded refusal before a renderer decodes or stages a range. It validates the parked actor and receiving sequence against the current issued lineage and checks that the actual guest checkout fits within the scheduler loan. It sends a negative receipt with zero guest debit, returns the exact raw allocation through a vacant return slot, and only then schedules the original actor's continuation. The positive and negative receipts have distinct frame-return checks.

The new Rust integration case checks stale checkout, zero host credit, allocation identity through retry and the eventual ordinary actor result. Its test fixture uses the real executor and a separately paid renderer fixture. The Rust case remains uncompiled. Independent Buffer/Ajv run 20270101T103405242Z-11743-bzz3do passed for both receipt variants. Tree-sitter parsed the changed files in run 20270101T103425243Z-12105-t0fi1i.

The production sender and pool drain still require the funded cross-thread owner handoff. The mounted host-copy transaction now exclusively owns its builder and cursor between bounded steps, and still has no guest page publication. Its evidence is in [the host mailbox report](📓️native-range-mailbox-custody.md).

The focused native codec test's MCP observation timed out at 300 seconds, and its process and lease subsequently disappeared without a test result. The same exact selection resumed through the managed CLI in run 20270101T104544908Z-25580-b7njsf. This run still needs compilation and a current-source receipt.

## Fixed wire custody and current checkout

The shard now has an inline fixed wire slot. When occupied, the executor keeps the shard resident and wakes the renderer's range wait. Its exclusive frame lease can borrow the same fixed bytes under the executor state lock. The old test Vec path still retains and returns its distinct allocation. Its acknowledgement API cannot acknowledge the fixed wire.

The paid renderer decoder now borrows the wire only when the exact executor checkout and pending Effect match under the same lock. A busy shard defers with zero copy debit. A stale checkout refuses before decode. The Rust fixture uses the real executor state lock to test contention and checks that the lease still holds the same allocation after the original actor ceased to authorize inspection. The neutral checkout/debit law passed with Lodash in 20270101T105622327Z-39377-e9l4na.

The test positive-acknowledgement path now builds its bounded reply, posts the host work receipt, and then applies the actor receipt. The final typed settlement is exposed after both actions succeed. The host-page transaction now uses the actual same-Source page registry for one page and retains the actual supplied owner for recovery, as detailed in [the mailbox report](📓️native-range-mailbox-custody.md).

The fixed sender remains disabled pending paid retirement of the originating wire, and the guest response still needs a typed admitted mailbox. The latest Rust edits have syntax checks and an independent fixture, while managed Cargo build 92754 and Pages runner 44527 remain in their host capacity queues.

## Atomic claim and receiver retry

The shard executor checks the current actor, guest-issued checkout, receiving sequence and stamped Effect while it admits the renderer's eligibility predicate under the same lock. Only an eligible caller acquires the exclusive frame lease. A second claimant and transient lock contention return Busy instead of reporting that the frame disappeared. Returning a live lease re-arms the coalesced readiness notice without moving the frame. The executor test now returns and reclaims the original allocation through the actual outcome wait before applying its receipt.

The updated neutral fixture passed five claim, inspection and debit cases in 20270101T110342257Z-46818-u1x8ms. The executor and renderer Rust tests remain uncompiled.

Fleet host and settling evidence is in managed runs 20270101T110259882Z-46205-vv609p and 20270101T110317063Z-46466-ymx6wx. The only fresh sealed peer identified for investigation, g1-m03, reported disk and headroom pressure. A dry-run found no leaked processes and only 49,238,016 reclaimable bytes in two rebuildable partitions. Its live processes and leased partitions were left in use. The local Rust scheduler lowered its requested Cargo grant from 2,112 MB to 1,216 MB under its normal policy and remained queued. The 1,792 MB Pages catalog stage remained queued separately.

The executor now calls the source-funded fixed-wire close driver on its resident shard while the fixed slot is occupied. Advancement schedules one more bounded close step. The actor can resume only after the driver reports the wire retired. A pending result retains the same owner without spinning, and a failure becomes a retained executor fault after the state lock is released. The fixed sender and actor-facing response remain disabled. Syntax validation passed in 20270101T110815460Z-52115-z26v4x; the implementation has no Rust compile or native end-to-end result yet.

The durable managed Rust job subsequently cleared the reduced memory grant and compiled dependencies. Live log check 20270101T110856765Z-52906-rqrg3k observed Cargo compiling framework packages with no target test result yet. The Pages catalog runner remains queued for 1,792 MB.

## Fixed-wire test handoff

The fixed shard transition is now callable only through the testkit. It verifies the still-current actor, issued input, receiving sequence and committed wire before applying the existing actor receipt. The executor records an exact receipt failure without treating it as permission to replay. It keeps the inline wire resident and pauses the close driver until the renderer returns its exclusive lease.

For a positive receipt, the same-Source renderer must project the typed pool slot, then post a separate retirement permit before returning the fixed lease for in-place actor-funded close. For a refusal before decode, the renderer posts the negative wire, applies the real actor refusal, posts its retirement permit and then releases the exact lease. The fixed path does not copy the wire into the legacy Vec return slot. The actor resumes only after the actual close driver returns its wire-retired fence. Production acknowledgement, sender activation and mounted guest delivery remain open.

Six neutral release gate cases passed with lodash and Ajv in run 20270101T111824115Z-63235-fdc6h0. Tree-sitter parsed the changed executor, shard and renderer files in run 20270101T111801079Z-62895-6lbokb. The real Rust path remains unverified. Managed Cargo 92754 is compiling dependencies with its 1,215 MB grant; Pages runner 44527 still waits for the 1,792 MB catalog stage.

The installed artifact receipt remains 44f51827c0fa402ede5baa99e4e4b5fbbfe20c8a4ff7be0e6afd4b970f2e3b1d. The Block2D, Block3D and Block5D loopback routes all returned HTTP 200 in run 20270101T111801079Z-62896-ks8c29.

## Fixed producer and live clock fixture

An explicit testkit selector now mounts the direct fixed producer on the same executor used by the receiver fixture. The fixture binds its Mock instance through the genuine OriginalJobFixtureCaller context and uses that exact clock binding in the real shard grant. The direct producer writes the actor's capture into the resident slot without a temporary ShardOutcome or Vec. The existing Vec fixture remains available for the independent ownership test.

The authored executor test drives both accepted and refused receipts through resident retirement and ordinary actor return. The renderer test additionally requires the paid positive handoff, zero-credit refusal behavior, a separate retirement permit and resistance to duplicate receipt application. A refused wire keeps the original range effect for ordinary settlement. These are test gates, not measured outcomes. The Rust sources passed tree-sitter validation in 20270101T112417878Z-69709-lgt6e3. The current managed Cargo run is still compiling dependencies, and this new end-to-end fixed-wire suite has not executed.

The production sender and actor-facing response remain disabled. A fixed capture that cannot commit wire bytes needs a controlled retry or refusal before the producer can be activated in the mounted path. The current runtime does not have a production receipt proving that handoff.

## Fixed producer without a clock

The executor fixture now runs its fixed-wire selection with an instance whose
original Source clock was never bound. The new
fixed_native_wire_unbound_clock_returns_the_original_effect regression drives
the actor to a terminal outcome and checks the actor and all fields of
the original range effect against the neutral wire fixture.

Managed Rust syntax check 20270101T113007660Z-76190-o5yt5x accepted the fixture and
test sources. The executor test has not run. The separate renderer codec build
20270101T104544908Z-25580-b7njsf is compiling dependencies with its original
1215 MB admission grant. The 1792 MB Pages catalog step is still queued under
host memory and swap pressure. Managed browser source run
20270101T113039164Z-76694-7e56s7 passed 114 tests across 13 files.

