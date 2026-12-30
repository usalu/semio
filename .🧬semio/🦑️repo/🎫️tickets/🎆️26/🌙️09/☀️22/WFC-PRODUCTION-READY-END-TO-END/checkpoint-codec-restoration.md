# Checkpoint codec restoration

The live checkpoint was moved to import `graph/🗜️codec/🟨️.mjs`; that module and its declaration were absent. Restored a single gzip codec at that exact path, preserving bounded decompression, both SHA-256 digests and lengths, and the optional independent encoder used by the existing tests. No checkpoint/headroom files were edited.

The existing codec and pack integration tests passed (2 tests, 28 assertions), including fflate interoperability, tampering and bounds. A direct Bun import of the live owner-checkpoint module succeeds; `repo fleet status` and `repo --help` return successfully, though the status reports sealed implementation and does not prove a full live CLI bootstrap. No graph build was launched.
