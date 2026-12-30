# Replay coverage test path

The channel archive replay-coverage-wire module declares 🧪️tests/🦀️.rs, but its source directory contains only 🦀️.rs. A repository-wide search of the wire module references found no relocated equivalent Rust test. The archive crate mounts the wire module. Claim lookup returned no owner but warned that its store was incomplete, so it is not reliable proof that no other worker owns it. No source was changed.

The missing test module now exists with neutral command and reply vectors, canonical varint, truncation, chunk/offset, status and page laws. protobufjs independently reproduced all five byte vectors; Rust source parsed successfully. Rust tests were not run.
