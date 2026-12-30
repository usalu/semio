# 🚀️ Stack D notes

## Written
`d2-3d-replay-rules.patch` — only the "3D replay rules" part of D2c (design §7). Ships alone.
- 3D `connect-synapse` refuses a wire that closes a cycle (self-loop included); its inverse is empty when refused.
- 3D `delete-widget` removes the widget's wires (diff, inverse rows, retained replay in `🏠️host`, TS mirror, `x-semio-inverse-rows`).
- Laws: `wire_rules_hold_on_replay` (cases in `🧬️mutations/🧪️tests/🔬️unit/🕸️wire-rules/🔣️.json`) and the updated `❌delete-widget/📍️removes-a-middle-row` fixture. Both should be red without the patch (by reading).
- Independent check: the case file and the new after-fixture were recomputed by a plain Python graph walk when the patch was generated. No third-party library oracle and no TS test were added.
- Listed in `../generation3d-next/apply-d.sh`; `--check` passed over B + C + D (56 patches). Not compiled, not tested.
- New crate edge `3d-mut-widgets -> 3d-mut-synapses`: refresh the lock files after applying (`../refresh-locks.sh`).

## Not written
No `d1-*.patch`; D0, D1, D2a, D2b, the rest of D2c (field type, keyed diffs, codec duplicate rule), D3, D3b, D4–D7.
Reason: D1 needs `Sequence` with alias, retained-clone, retirement, JSON, pack, DSL-record and native-receive support inside the value crate's fail-closed ownership, and D2 changes a field read at about 1,000 non-test sites in about 200 files. Neither can be made compile-safe by reading alone in one pass. They need a compile loop, D1 first as its own gate.

## Carry into D3 and later (parent's rules, not yet in the design text)
- Avoid needing a stable encoding: digest the op bytes where they arrive and let the app digest the bytes it hands out; only a re-encoding path pins stability with a literal-bytes fixture read by both sides. A mismatch means rebuild, never a user error.
- No command answers from an old graph during a rebuild: it waits as a pending job (progress, cancel, stepped); the document edit is never held back. A synchronous command that cannot wait is listed with file:line in the design and rebuilds for itself for now. No second mechanism.
- The file:line list has not been traced.

## Found on the way
2D's retained replay (`🌀️generation2d/🌉️apply/🦀️.rs`, `DeleteWidget` arm) removes only the widget, while its diff cascades the wires. Not changed here (read, not run).
