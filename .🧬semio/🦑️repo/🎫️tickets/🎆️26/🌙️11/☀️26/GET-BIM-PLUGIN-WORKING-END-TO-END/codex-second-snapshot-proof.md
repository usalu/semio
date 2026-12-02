# Second Build Snapshot Proof

At this inspection the staged BIM module receipt identifies WASM `da6266e818314bb03080b19df58decda89eae48a40088b2e5fdecc5cdb174394` and source tree `46bbb83b4b8fa0a5dc7ee7f75b66d6a90960a4d56b679d680a1793d0e766ab43`; the adjacent `🧾️sources.json` has the same source digest and 7,866 rows. Independently hashing each listed path gave these point-in-time results:

| Source root | Matching | Missing | Differing |
| --- | ---: | ---: | ---: |
| `/Users/ueli/.l/3f08/s/main` | 7,389 | 461 | 16 |
| Live workspace | 7,847 | 0 | 19 |

The earlier audit's ten changed live files happened to match the lane at its inspection time. That no longer establishes a complete or stable source generation: the lane has a mutable `main.state.json` with generation 59 and no `.snapshot.json`. It is not a valid checkout-snapshot root and cannot currently establish the publication's 7,866 source bytes. The separately mentioned snapshot `d78905c9347c` is identified in `retained-close-scope.md` with the physical-contract test, not with build `ws9kKCQ`; this audit found no evidence that it is the second build's snapshot. A shallow search of the machine state areas did not find that ID or a holder directory; this is not an exhaustive search.

The component source digest is not a checkout snapshot digest, and the staged component receipt has no snapshot root or checkout digest. No exact source-generation identifier for `ws9kKCQ` has been established from the evidence inspected. Do not equate the fleet lane generation digest or the unrelated snapshot ID with it.

No exact strict-activation command can be certified: neither a proven held snapshot corresponding to this receipt nor isolation of activation's shared module and receipt writes from the running server has been established. A hypothetical environment invocation alone would risk touching shared activation state and could make a false freshness claim. The read-only receipt comparison above does not bind or restart a port, change sources, or write a receipt.
