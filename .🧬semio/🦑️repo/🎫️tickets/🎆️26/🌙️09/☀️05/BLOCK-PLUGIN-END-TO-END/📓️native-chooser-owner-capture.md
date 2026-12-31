# Native chooser owner capture

The companion chooser remains disconnected. The current native mesh file-open effect has no authenticated command-to-effect association at the host. Adding the currently focused window or currently bound document to it would attach a delayed effect to a different owner.

The mounted command has an activation and action sequence, and retained operation ownership has an operation and generation. Those are available on the producer side but are not attached to ordinary mesh file-open effects at the native host boundary. The original-media-only picker custody path in 🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/🎞️raw-media/📤️picker.rs checks its original-media loan and its own optional mounted origin; it does not carry an arbitrary mesh picker and its origin consists only of activation generation and action sequence.

wasm-program-exchange/🦀️.rs constructs operation completion publications from frames separately and appends BackgroundPublication.effects as a separate PublishedOperation with operation: None. Thus the frame pump and queue_operation_host_effects cannot associate an ordinary mesh picker with a particular operation, even when frames are adjacent. The asynchronous publication may contain unrelated interleaved effects.

PendingFileOpen records only plugin/instance, controller and request data. The sequence witness cancels a superseded pick, but it does not prove a specific window or document binding. Completion validates the sequence and current plugin/instance session, so it is insufficient to admit the new private selected graph. The existing regular single-file route is unchanged.

To complete the route, retain the mounted window witness and complete ShellSyncOwner plus the command operation/generation when the originating action is actually admitted. Transfer an unforgeable association with the specific picker effect across the typed effect outbox, guest publication, native exchange and deferred host-effects queue, rather than pairing it with surrounding frames. Admit the chooser only when this captured identity still matches the live window and exact binding; pass that same identity and revocable witness through the pending request, asynchronous reads and completion. Reject a stale owner both before starting and after returning from the dialog and during bounded reads. Cancellation or actor close is not an acceptance receipt for a performed mutation. The roster and private source must remain held through the eventual explicit actor acceptance/retirement barrier.

Validation still needed at the actual wire boundary: two interleaved operations, delayed completion after focus change, same plugin/instance after binding rotation, cancellation while a dialog is open, and an ordinary single-file request. A pure equality fixture alone would not demonstrate that the real producer identity reached the matching effect.

## Retained effect identity first stage

The scheduler-owned file-open identity now requires and carries the mounted action origin from the same OwnedHostEffect as its request, operation, generation, instance and issuance token. The neutral mounted-file-open-issuance fixture includes a mounted but originless picker and requires refusal. Independent and non-picker effects remain in the existing ordinary path. This identity is still only a producer-side value: no scoped picker effect is emitted, no mounted window/document witness has been associated, and no new chooser route is enabled. The existing producer outbox drain remains unchanged.

The repository limits check reported zero violations; the containing instance-jobs test unit is near its physical byte limit (251119/262144). A light Rust parse request waited for machine capacity and was canceled; compilation and the new in-crate fixture test remain unrun.

## Isolated host origin registry

NativePickerOrigins holds at most 32 entries. Admission requires a nonzero mounted action origin, nonzero binding generation, bounded nonempty binding strings, a unique origin, and the real NativePickerOwner witness matching plugin, app and instance. Lookup rechecks the full ShellSyncOwner and live window witness; retirement removes the exact origin. The neutral fixture covers a delayed origin, window invalidation and replacement of each document-binding field.

The registry is deliberately not attached to dispatch. The real sequence is issued inside wasm-program-exchange and the activation generation is assigned to the validated command-page cursor; their correlated receipt is not exposed to the Shell alongside the chosen window. The present isolated API cannot itself establish that its supplied origin was actually issued by the command. No production caller can use it for chooser authorization until that receipt is propagated and captured at admission. Existing single-file behavior is unchanged.

The repository limits run could not evaluate compile units: four unrelated missing module paths were reported in staged-custody, media-transfer and shell-surfaces during concurrent work. The Rust fixture test remains unrun.

## Native retained command admission

The native kernel client previously gave each outer CommandEnvelope a fresh sequence independent of the encoded AppCommand sequence. The guest requires the retained cursor sequence, envelope sequence and decoded manifest sequence to agree before it attaches MountedUiActionOrigin. Consequently a normal native command has no guaranteed mounted origin.

The new opt-in exchange_commands_with_origin path uses the encoded sequence for exactly one nonzero AppCommand::Command and returns a non-clone MountedCommandAdmission only after the actual retained page driver reports successful completion. The receipt contains that sequence, the driver batch generation and instance. It proves page ingress only; the bridge must also validate the returned invocation frame, keep the same admitted window witness across the await, and move the receipt into the origin registry. No consumer is connected yet. Multiple, unrelated and zero-sequence requests receive no origin. The existing exchange_commands path continues to issue its prior independent envelope sequences, preserving existing ordinary file and original-media behavior.

Despite the field name MountedUiActionOrigin.activation_generation, the guest currently constructs it from the command-page cursor generation, which is the kernel batch generation and not the actor lifetime activation generation. Original-media picker custody compares it with the actor lifetime activation generation. That distinction must be resolved at the real mounted lifetime seam before enabling the opt-in path for original media.

The neutral mounted-command-origin fixture covers a single valid command, zero sequence, unrelated command and multi-command/empty batches. Rust parsing and in-crate tests remain unrun: repo light-lane admission waited for machine capacity and was canceled (run 20261231T200032668Z-81147-4tg716). The focused limits run reported nothing near or over.

## Independent page and actor generations

Original-media picker adoption no longer compares a retained command-page origin generation with the actor lifetime activation. Its scheduler-owned origin must have nonzero generation and sequence and match the issued operation, operation generation and instance. Separately, the live instance key and NativeLifetimeSlot::admit_command_origin require the exact live actor lifetime and allocation. The independent UI-intent path, whose origin is actor-activation scoped, still checks the actor activation.

The original-media custody acknowledgement compares both fields against the exact saved page origin and independently checks the issued loan and current document. Neutral fixtures use page generation 47 and actor activation 12, reject zero/mismatched operation ownership, and reject foreign page generation/sequence receipts. The new and updated Rust tests are authored but have not run due to the machine-capacity constraint. Scoped repo limits reported nothing near or over (three source files, two compile units). No companion publication was activated.
