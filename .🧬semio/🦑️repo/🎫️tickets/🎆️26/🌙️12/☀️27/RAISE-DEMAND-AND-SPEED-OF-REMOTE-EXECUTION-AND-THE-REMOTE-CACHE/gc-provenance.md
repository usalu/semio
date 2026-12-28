# 🧾️ The collectors publish provenance first (27 December)

Stage `gc-publishes-provenance-stage`, on top of `lane-hold-unreadable-stage` and `lane-torn-origin-stage` (lean-builds). Not checked in the real tree yet.

- `applyGcV1` and its stepwise twin removed whole lanes without publishing their receipts; `relayout-leftovers` removed set-aside folders the same way. Both publish first now; what stays unresolved is kept, told in one line and counted with its size.
- Scratch tests: 14 of 14 new ones green, 9 of them red without the change. Four reds in `🧹️gc/🧪️tests` and one in `🧩️image` exist without the stage too.
- No result: `🔐️retention-io` and `🔁️churn` ran into the time limit.
- The native collector publishes nothing either, but it keeps every lane that has something to publish; it does not say so (`🛤️native/🛤️lanes/🦀️.rs:701`). For the next binary: count and name those lanes.

**A slip:** the agent ran `🔁️churn` three times, 58 s each, although it builds with real Cargo, which was forbidden to it. It used scratch folders for cache and store, removed since. Checked at 18:28: no process left, `~/.cargo` unchanged since 14:00, live cache unchanged.
