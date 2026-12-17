# Hourly target metering

The reader now retains an inline, drop-free SHA-256 cursor and consumes zone IDs in at most 256-byte pieces. Initialization, each byte piece and finalization are separately metered; the largest quoted step is 2,304 fuel under the 4,096-fuel mounted allowance. Invalid path lengths and selector bytes are rejected, and a second matching canonical digest still refuses ambiguity before parsing or mutation.

The source fixture contains 480- and 481-byte IDs, a long unrelated ID, the maximum 1,000-byte valid UTF-8 ID and a duplicate. Python hashlib independently generated and checked all nine target digests and the bounded-step fixture expectations. The Rust reader test now drives every fixture through the actual incremental walk and checks each step's fuel bound; it has not yet been compiled or run because the native queue is memory-bound.

The mutation's selected-zone copy quotes one plus the ID byte length, at most 1,001 fuel for an accepted target. It is under 4,096; its separate exact retained capacity and copy grant must still be admitted.

The isolated native replay compiled the exact production cursor, the text-draft target encoder and repository SHA-256 inside a 768 MiB grant (`20261213T000026691Z-98346-uazdng`) and passed all nine independently hashed cases (`20261213T000119669Z-6434-omai63`). It preserved the exact ambiguity error and enforced the 4,096-fuel per-step bound. The isolated executable used a test-only error representation and omitted the retained retirement derives. It verifies cursor behavior and does not stand in for the editor library, retained loan integration or mounted browser workflow.
