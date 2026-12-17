# Packet coordinator stored-ordinal quotes

Flat isolated candidates and SHA-256 bases: `🗑️generated/coordinator-stored-quote/inputs.json`, building on the root quote and piq packet sources. No live or piq source was edited.

The coordinator now quotes consumer and staging birth, retained cells-source and initial row/layout setup, batch birth, the real PagedList page reservation or occupied-slot append, and the occupied-span lookup plus row-sequence acknowledgment that produces `Stored { ordinal }`. The real source-bound cell receipt still verifies shape, original issuer and exact span before acknowledgement. Copy, capacity, depth, item and Work come from the actual paged and sequence child APIs; the stage's own metadata Work and copy are composed on top. The ActionPacket exposes the known coordinator quote through original fragment and PackBytes projection costs.

The first `PacketRows` sequence-driver advancement remains explicitly opaque, so these pieces do not by themselves drive an arbitrary packet from coordinator birth all the way to a cell. Callers must select and reloan this exact quote under the original source authority; the existing coordinator batch and native receiving acknowledgment are not replaced. Full geometry, routed cell publication, cancellation and nested sequence quotes remain separate. No complete Stored event or native integration test is claimed.

A small independent source/Work-boundary law passed. It checks the quoted staging composition, not the native allocation, held span identity, actual receipt or driver execution.
