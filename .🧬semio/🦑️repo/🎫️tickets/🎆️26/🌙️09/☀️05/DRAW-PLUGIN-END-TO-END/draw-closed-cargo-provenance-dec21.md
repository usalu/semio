# Draw Closed Cargo Provenance

The wwVYMdB component build completed, but its model stage rejected 4,911 source rows from the issued closed Cargo workspace mirror. The mirror paths physically resolved to files in the held Original and their digests matched its snapshot; the source roster nevertheless used mirror-relative paths absent from that snapshot.

The component-pass producer now carries the successful Cargo attempt's actual closing rebaser into unit source-roster projection. A changed path must remain inside the held checkout and resolve to the same physical file as its rebased canonical path, also within the physical checkout. Unchanged paths follow the existing route. Conflicting digests for a projected path are refused. Raw unit leaves and the strict model snapshot comparator remain unchanged.

The independent real-receipt replay using the issued mirror rebaser passed the unchanged model verifier: 16,627 source rows, no remaining aliases or snapshot mismatches, source digest `cd19faf497edf82348077835644be5666d0fa31b0e31e2dbf7e1fbfd2763f841`, and the raw Merkle proof remained unchanged. This replay did not launch a compiler or publish a component.

The component-pass neutral JSON fixture and SQLite oracle exercise direct and linked paths, identical-byte retarget and escape rejection, conflict refusal, and unchanged raw leaves. The existing invocation-provenance suite and the new fixture passed together: four tests and 19 assertions. Direct-file copies without a physically identical issued target are intentionally rejected rather than inferred from matching content.
