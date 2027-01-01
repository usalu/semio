# Native actor source handback

The closed mailbox now retires ordinary commands only at the matching revoked generation. A catalog or atomic item remains in FIFO custody until an empty recipient takes the actual item. The terminal runner likewise retains an actor with catalog source custody and exposes a separate exact custody handback after the mailbox has been drained. Returned owners must remain held by the host until the actual durability or explicit unbound outcome; handback is not a durability receipt.

The actor marks its shared private-custody flag synchronously after taking a private catalog or atomic item, before awaiting its handler. On a completed turn the runner reconciles the flag from the actor’s actual custody. Terminal shutdown parks a future only while that flag is set; an ordinary future retains the previous close behavior. Wakeup after explicit handback uses the existing scheduling handshake. An invalid catalog envelope quarantines its source instead of silently dropping it.

Tests authored cover FIFO preservation, exact private-owner handback, occupied recipient refusal, canonical encoded catalog commands, atomic frame handback, and the ordinary/private future close distinction. The latter uses a synthetic flag and is not an end-to-end source proof. Independent Node/Ajv fixture and FIFO checks passed in runs `20270101T133117578Z-4922-ia9w6n` and `20270101T134926199Z-84720-yvc9vh`. Rust tests have not been compiled or run.

A cancelled private future is now cooperatively polled in the existing worker scheduler with a fresh generation-bound waker. Pending preserves the same future; completion returns the actual actor for custody handback. Only explicit cancellation is eligible; a faulted future is retained and never polled again. The host must retain the runner while progress or custody handback remains pending. Unwinding inside an in-flight handler has not been proven to preserve temporary owners. The host still needs to consume and retain both handbacks, and mounted atomic admission remains disabled until its full authority, persistence, and close path are joined. No persistence or delivery is claimed here.

The scheduler regression is authored but unrun. The independent Node fixture law passed in run `20270101T140013075Z-30293-l9lgy3`; it models eligibility, not the Rust scheduler or actual source identity. A parser attempt failed because `rustfmt` was absent from the managed Python environment (run `20270101T135932351Z-27105-w0z3mc`). No Rust compilation or native end-to-end recovery was performed.

## Scoped quarantine handback

Actor catalog refusal now retains the exact originating `CatalogSourceScope` with each quarantined source. The handed-back `CatalogSourceCustody` can transfer one source only when the recipient is empty, both the complete scope and the `OwnedBlobSource` identity match, and no admitted entry aliases that source. This moves the real owner and does not declare the mutation unbound or the data durable. The host must retain the returned owner until the actual outcome is resolved; atomic intake remains disabled.

The language-neutral fixture and independent Ajv/object-identity model passed in `20270101T140347468Z-45516-cyvo2j`. A focused Rust test is authored for exact scope and source, stale scope, occupied output, admitted alias, and retained bytes with an independent BLAKE3 oracle; it has not been compiled or run. The ordinary actor path is unchanged.

## Recovered actor registration join

`attach_terminal_catalog_registration` moves the original existing guard into the recovered terminal actor only after its FIFO has been handed back and the exact sealed port allocation matches the closed mailbox epoch. It compares all binding fields with that port and requires the exact admitted catalog scope with actual bound mutations and roots. The guard must itself match that binding and the retained source; aliases or an occupied guard slot refuse. Every refusal leaves the guard in its input option. The terminal actor lock serializes the join against custody handback.

This validates rooted mutations, not a fully authenticated atomic group or persistence receipt. There is no live registration producer/caller yet, and neither atomic admission nor publication is enabled. Focused Rust tests for closed mount pointer identity and rooted guard adoption were authored but have not run; there is no end-to-end recovered actor test yet. Independent Ajv and identity-model fixture verification passed in `20270101T141037870Z-74329-1h57v8`.
