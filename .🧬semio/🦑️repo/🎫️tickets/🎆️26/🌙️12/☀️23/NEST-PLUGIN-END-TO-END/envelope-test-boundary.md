# Envelope test source boundary

The host lib-test closure grew beyond the 262,144-byte boundary. The archive roster and progress helper now live in a private module shared by production and a separate `archive-roster` integration target. Both original corpus tests and their JSON fixtures remain intact; no production API was exported solely for testing. The original archive failure and optional-head refusal tests moved to their helper owner’s existing integration target.

The exact host lib-test reader now reports 260,957 source bytes and 2,777 active lines; the WASI production reader reports 258,661 bytes and 2,741 lines. The standalone roster test resolves to 4,590 source bytes plus both original embedded JSON fixtures. Its independent graphlib TypeScript twin passed one test with three assertions. The Rust test target has not been compiled or run.
