# Receiving variant cross-check

Read-only review after release cut `c1a63edfdad7` reported E0004. No compiler or production edit was started.

`🧰️framework/🔨️modules/🧵️job/🛬️receiving/🎟️work/🦀️.rs:68-75` defines `Receive`, `ReceiveWithWork`, `ReceiveScoped`, `Recover`, and `RecoverValue`. `🎟️state/🦀️.rs:49` exhaustively matches the first, second and both recover variants, omitting `ReceiveScoped`; this explains the actual compiler E0004. The live file and frozen file were byte-identical at this read. The separate `matches!` predicates are not themselves exhaustive matches.

A second definite inconsistency is in the downstream context, which mounts `⏱️context/🛬️observed/🦀️.rs` unconditionally at `⏱️context/🦀️.rs:76-78`: lines 65 and 69 construct `OriginalReceivingOperation::ReceiveWithWorkValue`, and line 77 constructs `::ReceiveObserved`. Neither variant exists in the same live enum. That file was also byte-identical to the frozen cut at this read. Once receiving compiles, this source will fail name resolution unless the owning implementation aligns the observed and exact-value paths with the actual scoped operation contract. Do not paper over the mismatch with a wildcard that discards scoped output or observation.

A bounded search of the job subtree found no other exhaustive `OriginalReceivingOperation` match outside the state arm; context constructors for `Receive`, `ReceiveWithWork`, `Recover` and `RecoverValue` refer to existing variants. This is not a full typecheck or proof of the semantics of the owner's concurrent patch. Evidence `20261220T071157186Z-98954-4y8odw`, `20261220T071205533Z-99081-8zfqo8`, `20261220T071218354Z-99246-7p53x4`, `20261220T071234826Z-99500-mj80fi`.

## Follow-up after live owner edits

The shared source now has a `ReceiveScoped` match arm and the three context call sites now construct that variant. A bounded framework-wide lexical search found no remaining explicit `ReceiveWithWorkValue` or `ReceiveObserved` enum constructor (`20261220T071443370Z-1849-13dhq5`). The observer's `NativeReceivingInvocation::issue` and `NativeReceivingObservedPoll::matches` are public in the owned protocol crate (`20261220T071436882Z-1741-xpd4yw`). No additional definite unresolved symbol was identified in this scoped inspection. The peer's live edits may continue to change; the source review does not prove that the typed observer borrows, retained accounting, or cross-crate code compiles. Native compilation and behavioral tests remain outstanding.
