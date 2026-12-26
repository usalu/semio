# Members open by their head (scratch clone, not in live)

Target: `🏪️store/🧩️composition/🚪️open/🏭️operation/` (`operation.rs` → `🦀️.rs`, `operation.Cargo.toml` → `📦️packages/🦀️rust/Cargo.toml`).
Cloned from live when written; re-diff before copying. Generic for every editor kind with members: they all open through this
operation, whose hydration targets a store and so replays only the edits after the head. Parse-checked only.
Law still missing: a composed document saved and reopened, member state and unit count by head against replay.
