# Write law Drop panic: root cause and fix (2026-11-30)

Law: `owned::tests::drawing_owned_cad_text_and_json_routes_emit_independently_readable_bytes` (package `semio-s-artifact-draw-drawing-write`).

## Root cause (test fixture, not production)
The law creates one `issuer` store per route (dxf, dwg, txt x2, json) inside a loop. After `close_job(...)`, `caller.retire_exact()` and `close_owned(handoff.output)` it let `issuer` drop at the end of the iteration. A store may only drop after its owners reach the exact terminal-empty shallow-shell state, which needs the store-level close loop. The sibling `drawing_owned_serializer_original_routes` runs that loop (`close_owned_terminal_is_empty` / `close_owned_demands(4096)` / `close_owned_step` under `effect_turn(retirement_grant(..))`) and asserts terminal-empty before the store drops. The CAD/text/JSON law omitted it, so the first store hit `Drop` unclosed (`close-host-drop-and-pair-merge:118`). The job close, the serializer routes and the shared helpers are fine; no production route leaks.

## Fix
Appended the same store close loop plus `assert!(issuer.close_owned_terminal_is_empty())` at the end of each loop iteration.

## Changed files
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🧪️tests/🦀️.rs`

## Verification
Single run: `🗑️generated/write-law-1.txt`: 1 passed; 0 failed (0.98 s).
