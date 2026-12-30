# Store child borrow recovery

Native run `20261229T201014146Z-41302-29adzi` failed because the unconditional child-store `🔎️borrow/🦀️.rs` module was absent. The parent also mounts the test-only `🧪️tests/🔎️borrow/🦀️.rs`, which includes its adjacent CSV. Live and browser cut df021b had parent SHA-256 `a949fbad0a5609d6271d482c818b572346752fd2f20b1e877c0187c25e2dd545`.

Read-only mesh runs `20261229T202049100Z-47580-dey5xv` and `20261229T202049099Z-47581-xainsi` found both g1-m18 and g1-m20 have that exact parent and matching borrowed-owner code `9297cd0c6309696ac761151b365b586e8331e5b644497644a9daa7fbd0ac3fb3` (262 bytes) and test `7fac14bfdda01476de46ca8007e1e0bbd16fb17dede77454f3d6ef588c05447c` (1408 bytes). Their CSV reads `20261229T202125685Z-52341-wjsoa7` and `20261229T202125685Z-52340-hvywho` match `636dde9cfa92864f51e3ab4b62bf21f7c816b9ee8459ad98835bc1f17bff9f85` (95 bytes). The helper matches the root's borrowed optional Arc, exact downcast and lifetime.

Claimed the three absent paths. In `20261229T202228389Z-58571-8b7beb`, freshly read and validated m18 bytes against the peer hashes, checked parent digest and all target absences again, staged each on the destination filesystem, and linked each absent-only. All three post-publication digests matched. No existing files or sealed cut were modified.

Pinned rustc run `20261229T202257640Z-61348-0lvw9m` compiled the actual production helper in a small standalone test against the recovered CSV. Absence, exact pointer and unchanged Arc count, and wrong-type refusal passed; an independent SQLite query checked the CSV case expectations. This does not substitute for the full crate or browser release build.
