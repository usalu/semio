# V1 ingress quote producer stage

Flat candidates and exact input hashes: `🗑️generated/v1-item-quote/inputs.json`. The candidate depends on the staged native source and packet quote files listed there. It has not been mounted or native-typechecked.

The producer selects the ActionPacket's own quote for its current source/packet/scan phase, preserving item count and the original source turn, native decoder identity, body, and Work ceiling. Missing Work returns no selection; opaque packet phases are explicitly refused. The quote is rechecked immediately before the first callback. Source admission's empty no-op does not initiate a witnessed child.

The caller and callback both check the complete combined quote before the witness is spent. The witness has its own one-item, one-Work and fixed-copy reservation; the child gets precisely its quoted physical dimensions and Work, so it cannot consume that witness and a clipped grant cannot record the witness alone. Successful and failed native replies remain in the existing NativeReceivingChild; success acknowledgement is unchanged. Recovery validates the frozen demand, Work, ceiling, body and admissible grant against the same source turn and decoder rather than selecting a fresh producer.

A small Rust harness compiles the actual extracted quote-combination function and exhaustively checks nearby item/copy/depth/Work grants and arithmetic overflow; it passed. This does not execute a real native receiving callback or prove integration compilation. Separate progress/acknowledgment turns and the original Pending recovery behavior are unchanged. The octet and JSON driver quote remains opaque, so this is not a complete mounted paste path.
