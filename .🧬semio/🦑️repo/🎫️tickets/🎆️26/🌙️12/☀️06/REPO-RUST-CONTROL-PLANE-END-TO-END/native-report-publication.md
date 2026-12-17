# Native Report Publication

A pre-cancelled report previously returned success and wrote into an empty diagnostics store. Existing stale temporary files could also be removed before the first cancellation check. The exact Rust fixture reproduced the first defect `20261216T060535071Z-77516-6naehn`.

The native writer now checks cancellation before encoding, enumeration, staging, retention and rename. It streams the bounded encoded value to an exclusively created temporary file before retiring any retained files. A cancelled write preserves the previous report and removes its own temporary file. The writer validates the complete bounded directory inventory before making retention changes and refuses a linked report directory.

All ten exact Rust publisher tests passed `20261216T060729757Z-81008-922c87`. SQLite independently reproduced all five publication and cancellation decisions `20261216T060729731Z-81010-w4a6wl`. The schema compile caller also bounds the Cargo report read, handles cancellation before the child and after its successful exit, and returns a terminal output error after publication. Five exact schema compile tests passed, including the early and late cancellation cases `20261216T060931529Z-84807-byeaa0`.

The existing TypeScript named graph report owner retains the diagnostics backing-store lease across consumption. The native publisher change protects cancellation and individual publication. Native and script writers now serialize retention and publication on the same persistent `reports.lock` file. The physical lock does not replace the script owner’s mounted backing-store custody, which remains an open condition for native named graph output.

Eleven exact Rust publisher tests passed with the shared writer. A separate actual Bun process then held that writer via the TypeScript physical-lock implementation while Rust rejected publication and retained the active predecessor `20261216T061530674Z-96579-ztsfdd`.

## Frozen release recheck

The current native reporting source passed all 11 ordinary Rust tests and the independent Bun-held writer exclusion case using the current frozen release dependencies `20261216T073007844Z-19017-q99ca7`. The suite covers the exact 256 UTF-16-unit publication boundary, owner path checks, atomic replacement, retention, cancellation, and byte-for-byte JSON output. Bun held the real shared report lock while Rust attempted publication.
