# WGPU Source Loan Audit

The captured report records invariant refusal “original source loan refused foreign or closing caller context”, with zero retained progress, but contains no callsite, loan closing flag, or root and clock identities. It cannot alone identify which disjunct failed.

## Normal deferred completion

- Runtime apply (frame-actions/runtime-apply/🦀️.rs:495–525) validates the source while the returned interaction remains present, then drives clipboard work and calls close_original_step. It returns without releasing the interaction if source closure is incomplete.
- FrameDeferredCursor::close_original_step (frame-actions/🦀️.rs:543–549) keeps original present until the loan is terminal; RuntimeDispatchSource::close_step (line 33) validates clock and epoch and calls the loan close step.
- The loan close (job/context/source/🦀️.rs:191–201) runs in several paid actions: the first successful action sets closing=true, later actions return the alias and clear the slot. The next normal completion poll still sees both interaction and original and calls live validation, which explicitly rejects closing at line 185 even if roots and clock match. The mailbox returns the completion to the queue after every apply (mailbox-impl/🦀️.rs:126–138), and its pump can select it repeatedly, including within one incoming context. This is a deterministic reachable failure sequence and does not require a cross-frame rebind.
- New deferred work only admits a source after interaction checkout and reservation (runtime-apply:345–373); existing source admission validates rather than replacing it. This code does not establish an early rebind as the cause.

## Recovery and alternatives

Native recover_original_frame_step (mailbox-impl:18–87) first selects pending maintenance refusal, then returned maintenance, then returned deferred owner; it cancels maintenance reservation or deferred work as appropriate, validates and closes clipboard/receipt, returns interaction, then parks the cursor. It does not itself start cursor source retirement while retaining interaction. close_returned_interaction_step (runtime-apply:229–255) similarly returns interaction before beginning cursor close. These paths can still reject a foreign or already-closing source presented to their live-validation prelude, and ResumeDispatch and admission paths also call live validation. No recorded evidence identifies the active arm.

For a conclusive reproduction instrument the refusing callsite/arm and log loan closing, roots-match, clock-match, source identity, actual parent identity, and incoming/source epochs before returning the refusal; distinguish the normal retirement sequence (same identities, closing true) from a genuinely foreign context (roots or clock false). Preserve and test rejection of foreign roots and bound clock while allowing only same-owner retirement to progress. A regression should retain an interaction over at least two budgeted source-close turns and demonstrate that it eventually returns, including a foreign-context negative case.
