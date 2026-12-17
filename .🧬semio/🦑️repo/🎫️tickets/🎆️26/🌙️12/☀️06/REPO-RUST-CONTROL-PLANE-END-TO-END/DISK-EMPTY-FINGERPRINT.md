# Empty Disk Reclaim Fingerprints

The host capacity publication recorded 659 reclaim attempts and 609 futile outcomes while the release contended for memory. Two readings of the worker reclaim fingerprint showed that the empty `test-sandbox` directory had a different modification time. Its entry count stayed zero. The Rust temporary area also changed while Cargo was running. The controller treats a changed fingerprint as evidence that another scan may find removable work.

An absent directory and an empty directory now have the same fingerprint. A new entry or a change to a populated directory still changes the fingerprint. Unreadable areas still prevent a quiet verdict. The change leaves the reclaim thresholds and relief handling intact and applies independently of changes in other watched areas.

The new neutral fixture failed against the original implementation. After the change, 14 tests passed with 62 assertions across the fingerprint, below-hard, and host-backoff suites. SQLite independently reproduced all four neutral outcomes. The live controller process ran the installed generation during these observations. Its reclaim rate after activation remains unmeasured.

Evidence includes the live fingerprint reads `20261216T031310876Z-98125-nviit9` and `20261216T031334232Z-98681-c3hxui`, the failing test `20261216T031444080Z-2943-9otvg7`, the passing test `20261216T031505728Z-3623-te4h1z`, and the SQLite oracle `20261216T031505741Z-3624-fkwu9a`.
