# Graph fleet publication fallback

Canonical run `20261228T051738930Z-73478-swfdfc` reached the sealed-graph fleet publication phase. Its progress line advertises a 600-second phase budget; this line alone does not establish a fleet failure or a completed plan.

The authored `graph/📥️load/🤝️selected-exchange/🔌️attempt/🟦️.ts` documents and implements publication as an optional side effect. After the local attempt seals its graph and authority receipt, it returns the attempt result even when exchange refuses or throws. The exchange maps upload, network and bound refusals to an unpublished outcome and emits the `[selected-exchange]` report. The local sealed graph remains subject to its own validation; fleet publication is not a prerequisite for a successful local read.

The separate `🛡️publish-bound` arms a 30,000 ms publication deadline and a memory ceiling. Cancellation is cooperative through an abort signal; the 600-second display is not that deadline and elapsed time by itself does not prove a terminal failure. Read the actual exchange outcome and plan response.

If the canonical run actually terminates, its source capture line explicitly supports a retry of the same target with `--snapshot=sha256:3f7b23dac2d7749ef776d8eb9db3564386e4d116c7bf0dd51a007ca9f705c99f`. The exchange adapter intends a later attempt to reuse the local sealed receipt, subject to source/authority validation and retained storage. This is a supported same-source retry, not a guarantee of graph reuse or release success. No job, service or source was changed in this audit.
