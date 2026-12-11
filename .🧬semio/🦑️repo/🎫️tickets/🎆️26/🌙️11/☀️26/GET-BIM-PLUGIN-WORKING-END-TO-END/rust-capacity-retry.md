# Rust Capacity Retry

A Rust capacity timeout raised after the checker had removed its in-flight batch from the pending map; the exception path published unchecked without retaining that batch. The retry now merges the in-flight paths into the pending set only for the typed capacity timeout, retains newer paths, enforces the existing maximum path ceiling, and relies on the existing Rust minimum gap before retry. Closing still cancels work, and unrelated failures retain their previous behavior.

Focused run 20261210T004522874Z-88870-lhxk38 passed 5 tests; full fixture run 20261210T004532659Z-89483-re15hf passed 50 tests with 342 assertions. New edge cases cover a timeout without new edits and a retry that exceeds the queue ceiling. The existing original/newer case uses the fixture and SQLite oracle.

Source before: `ce65a076906d0464f1ec5638ed71c3de39ea274dc4e4f87f29f23d0b91689f6a`; source after: `aea0169164870bb9fc8d4534fa67aa9d2eb6ac2448257eff521612c990592ea8`. Tests before: `8543a124daa3a1fe999eb4211a93a1eda7856b26ce967705e73841786aa7a599`; tests after: `bcbaee68c6ad4fc6fbfca2f34afa45f1fcf05474e421a40a9797e0577772d5a9`. Patch `rust-capacity-retry.patch`: `b4ba701e74958536d4c1691456c219f40b1ebf8f9ba26413165bf3b95460b14f`. No daemon was restarted.
