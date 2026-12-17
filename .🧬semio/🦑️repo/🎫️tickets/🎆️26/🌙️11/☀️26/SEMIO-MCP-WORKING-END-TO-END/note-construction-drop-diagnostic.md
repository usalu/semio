# Note construction action drop diagnostic

The panic is `OriginalConstructionAction::drop` in `🌱️value/🎟️control/🧬️contract/🏭️construction/🦀️.rs`. Its condition requires phase `GrantRefused` or `Settled` and both producer-reply slots empty, unless already unwinding. Thus the message alone does not establish that a reply slot is populated: dropping an action in Fresh, GrantStarted, Granted, or AcceptStarted also violates the invariant.

The original issuer binds action identity to the exact work binding and source turn. Grant and accept producer replies must be recovered and settled under that owner; completion has its own paid payout and retirement protocol. Candidate callers include the value encoder, decoder, receiving and paged-text owners; a panic location alone does not select one. The safe diagnostic is the pending full backtrace, with action phase, reply-slot presence and owner state captured at the actual drop, followed by a focused test of that owner's error/cancellation cleanup preserving grant, accept and original source custody. Do not mask the Drop assertion, synthesize settlement, or guess from loading progress.

At inspection the backtrace replay remained in document load (`Running 97/98`, poll 5); no backtrace had appeared yet.
