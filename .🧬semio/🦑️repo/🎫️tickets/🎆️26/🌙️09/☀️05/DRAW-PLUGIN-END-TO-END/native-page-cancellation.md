# Native Page Cancellation

- `put_blob_page` uses the existing checked batch: cancellable tail scan, 4096-byte append windows, interrupted record truncation, and sync before success.
- A cancellation regression exercises a 65536-byte page, verifies no page was published after mid-append interruption, and checks a subsequent write and readback.
- Per-effect traces are allocated afresh by `derive_ctx`; actor and generation alone cannot distinguish simultaneous archive operations. A scoped plan and subsequent page effects require shared explicit operation authority.
- This storage change does not connect the native router effect handler; scanning remains synchronous and must be offloaded from interactive steps.
- The focused Rust test is queued for repository capacity.
