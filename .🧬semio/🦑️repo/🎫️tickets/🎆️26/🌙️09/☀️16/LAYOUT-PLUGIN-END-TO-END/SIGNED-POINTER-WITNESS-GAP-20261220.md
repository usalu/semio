# Signed Pointer Commit Witness Gap

The pointer journey currently records action request/result and a later persisted document batch. Its strict verifier requires a requested commit witness, a subscriber holding the same operation birth and digest, every offered page and accepted answer, and exact accepted/persisted envelopes on the same socket. The journey currently supplies none of that witness capture.

The normal worker action path explicitly rejects any request with commitWitness using action-witness-unavailable in actor-reservation/🎯️action-dispatch/🟦️.ts. The receiver and escrow implementation exists in actor-reservation/📥️commit-witness/🟦️.ts, but this dispatch refuses admission, so it cannot produce authentic offers for the normal pointer action. A real negotiated request, actor-owned receiver subscription and custody lifecycle must be restored and tested end to end before the strict journey can use its verifier. No evidence or synthetic subscriber was added.
