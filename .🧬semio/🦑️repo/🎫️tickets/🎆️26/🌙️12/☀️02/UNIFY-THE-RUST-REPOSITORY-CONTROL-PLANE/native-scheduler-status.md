# Native Scheduler Status

`repo scheduler status [--json]` reads the scheduler's existing checkpoint and event journal. Both implementations use the store names and finished-row window from the scheduler schema. The native reader checks the checkpoint sequence on both sides of the journal read, replays newer events, and stops at an incomplete journal line. It neither creates the store nor takes the scheduler's writer lock.

The read model uses the authored priority, aging, fairness, and table limits. It reports queue positions, running jobs, stop requests, progress, the host's reservation budget, per-agent shares, and the most recent 16 completions. It applies recorded events without deciding new admission. Other native diagnostics can reuse the read projection. The scheduler mutations are covered in [Scheduler Writer Authority](scheduler-writer-authority.md).

## Verification

- The native CLI and full TypeScript command agreed on English text, German text, JSON values, and an absent store. The isolated fixture had a TypeScript-authored checkpoint, duplicate journal entries already covered by the checkpoint, a torn final entry, and an existing writer lock. File digests and modification times stayed the same, and the absent directory stayed absent.
- Two native tests checked the shared event fixture and the complete 512-position queue with the 16-completion window. The TypeScript fixture and independent SQLite projection agreed on the sample queue ordering.
- The native scheduler source passed Linux GNU and Windows GNU Rust metadata compilation. Process parity was exercised on macOS.
