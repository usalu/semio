# Native TryMap funded-depth audit — 2026-12-04

The managed native TryMap run on cut e12ce23e2a73 compiled but both valid and refused laws stalled after 1,024 funded no-work turns. In the TryMap receiver, the initial receive demand previously returned the inner slot quote unchanged, while nested execution subtracts one from maximum depth before forwarding. The exact-quote caller therefore lent the child one fewer depth than its own demand, producing a deterministic no-progress frontier. The sibling validated map explicitly adds a nested depth.

The TryMap demand now adds one checked depth only when forwarding the inner nested receive; inner take, mapping and retirement quotes are unchanged. A source-owned neutral law compares the actual parent and child demand, including all untouched currencies, and the original success/refusal and cleanup tests remain. Root is running the native red/green check.

A separate limitation remains: this TryMap API gives try_from_native an arbitrary NativeDecodeControl but exposes no mapping work quote. The generic NativeReceiver default consequently cannot quote its Nested mapping phase. Forwarding exact inner slot work only before the kept value exists would not solve the callback phase; a real fix needs a bounded/quotable authored mapping contract or migration to the existing validation cursor. No guessed work ceiling or unrelated shared API change was introduced.

## Mapping admission

Managed V2 passed the depth quote law and reached the authored mapping; both existing laws then showed a zero-item denied nested turn still performed one work unit. The mapping branch now checks its existing fixed(0) demand against the original grant before checkpoint or authored callback, and returns zero work and progress on denial. The existing generic driver already exercises this denial before success and refusal. Native V3 verification is pending.
