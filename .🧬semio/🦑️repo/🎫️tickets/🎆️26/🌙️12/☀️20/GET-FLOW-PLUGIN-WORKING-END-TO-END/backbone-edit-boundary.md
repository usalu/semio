# Document backbone edit boundary

The failing 262,145-byte example retained an obsolete 256 KiB assumption. Both TypeScript and Rust `replication/ids` define `EDIT_MAXIMUM_BYTES` as 64 MiB, and both backbone implementations use it for the operation payload and complete-batch limits. The existing decoder's acceptance at 256 KiB plus one agrees with that authority; no production cap was changed.

The corpus now explicitly accepts both 256 KiB and one byte more and names the 255-operation example as a large edit rather than the absolute largest. The true raw operation boundary is exercised through the real `isShareableOperation` predicate with a single untouched 64 MiB typed-array backing: exactly 64 MiB is accepted and a one-byte inverse payload exceeds it. SQLite independently checks the same addition against the neutral fixture. The normal batch has the same 64 MiB ceiling but includes framing, so a 64 MiB raw payload cannot itself fit a normal batch. A separate small real encoded batch checks that the decoder accepts exactly its framed length and rejects one byte less, with SQLite calculating payload plus framing independently.

Focused Bun run `20261229T123134690Z-45878-lxy52o`: four tests pass, four larger unrelated corpus cases filtered, 11 assertions. Full 64 MiB serialized batch tests were not repeated during the active native build.
