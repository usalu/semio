# Scheduler detail in the fleet command

The Rust frontend now answers `repo fleet status --section=scheduler` from the scheduler owner's read-only checkpoint and journal. It shares the live policy and checkout checks with `repo scheduler status`. It projects queue position, shared tickets, per-agent service, elapsed time and progress into the fleet report. English and German render from the same message catalogue as the TypeScript implementation.

The native route test first failed at dispatch. The implementation then passed all 76 native CLI library tests. The neutral snapshot includes shared tickets, running and queued jobs, cancellation, progress and fractional agent shares. An independent SQLite query checked the rounded percentages. The public macOS binary matched TypeScript JSON and both text renderings for a populated journal. The isolated Linux ARM64 guest, with no Bun runtime or Go companion, rendered a German scheduler section and returned the empty scheduler JSON. Its read left the absent scheduler directory absent.

The fleet argument reader now accepts both joined and separate values for section, origin and limit. Its regression first failed against the TypeScript parser and subsequently passed with 42 tests and 6,137 assertions. The native parser continues to delegate unsupported selectors to the owning build runtime.

[Independent section comparison](verify-fleet-scheduler.mjs) · [Linux process assertions](linux-guest-probe.go)
