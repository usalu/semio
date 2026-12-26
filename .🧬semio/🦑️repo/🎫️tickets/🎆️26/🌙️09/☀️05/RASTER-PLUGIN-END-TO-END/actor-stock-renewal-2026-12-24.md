# 🪫️ Does a session run dry? (geometry, 2026-12-24)

**Stock: no, by reading plus a TypeScript law.** The renderer's one kernel pool is 2^52 per currency (`🖼️canvas/🧵️renderer-work/🔣️stock.json`); each actor operation gets 2^31 and draws a successor below 1/4 (`🔁️succession`), when no job, held output or turn is outstanding; below 1/16 new work faults typed (`plugin.original-stock-exhausted`, not the WorkLimit seen). 2^31 fits the guest's 32-bit `usize`; the wire is u64.
Law `🔁️succession/🧪️tests/🐘️cumulative` (2 pass, bun): 10 GiB of traffic survives by renewal; unrenewed it stops typed. It drives the host Source directly, not the guest, not the Rust twin.

**Limits.** A single job moving more than the remaining stock faults typed (renewal waits for it to finish). `OriginalSelfIssuedTurns` (document browser actor child, 64 MiB) is never renewed; whether the site uses it I did not check.

**The 3900×3000 crash is something else (hypothesis).** `original close demand exceeds the remaining Source grant` comes from `🧵️job/♻️retirement/🎟️context`. A `StepContext` takes its "Source total" from its own step budget (`⏱️context/📒️ledger:108`) unless a return budget or `bind_original_retained_total` says otherwise, so one 1.5 MiB release late in a small or narrowed step can be refused for good instead of waiting. Which context it was is not established; needed: the whole error line (it prints both grants) and the operation.

**Page check.** The receipt before the crash shows the remaining `maximumReleaseBytes`; about 2.1e9 means the stock is not it. To see renewal, replace `2147483648` (the operation grant inlined from stock.json in the main-thread bundle) by `268435456`: the session must survive past 256 MiB of traffic.
