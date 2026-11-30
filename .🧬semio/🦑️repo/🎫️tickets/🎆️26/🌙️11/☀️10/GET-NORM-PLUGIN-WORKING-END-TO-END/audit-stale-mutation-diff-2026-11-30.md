# Audit: Stale `Mutation` Diff Usages In Norm Plugin (2026-11-30)

Scope: every `🦀️.rs` under `✏️s/🔌️plugins/📕️norm/`, searched for bare trait `Mutation` used as `Mutation::<` or `Mutation<XSnapshot>>::diff`. Names ending in `Mutation` (for example `En1995Mutation::<`) and already-qualified `<X as protocol::ColdMutation<XSnapshot>>::diff` forms were excluded.

## Result

One bare `Mutation::<` hit found, and it was left unchanged. No `diff` call on bare `Mutation` exists in the plugin.

| File | Line | Code | Decision |
|------|------|------|----------|
| `📇️registry/🧬️contract/🖥️app-surface/✏️edit-rules/🎮️commands/🦀️.rs` | 245 | `protocol::Mutation::<D>::retire_cold(mutation);` | Kept |

Reason for keeping it: `retire_cold` is a method of `semio_os_kernel::Mutation`, not of `ColdMutation`. The test model confirms it: `fn retire_cold(self)` sits in `impl semio_os_kernel::Mutation<Document> for Operation`, while `impl ColdMutation<Document>` only provides `ReferenceDiff`, `diff` and `inverse`. Rewriting this line to `ColdMutation` would break it. The enclosing function bounds `M: protocol::Mutation<D> + protocol::ColdMutation<D>`, so the qualified `Mutation::<D>` path is valid.

## Skipped By Instruction

- `🏭️vdi3805/.../📸️snapshot/🧪️tests/🔬️unit/🦀️.rs` (already fixed, not touched).
- `🌍️en1997` and `🪨️en1996` trees (other agents). No bare `Mutation` hits were present in these trees anyway.

## Files Changed

None.
