# ☝️ 15: draw operators never answer inside the asking turn

Patch: `15-retained-fallback.patch`. Append `2d:15-retained-fallback` after `2d:13b-editor-limits` in `generation3d-next/apply-all.sh` (not done here).

## Change (`✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw`)

- New `☝️direct/🦀️.rs`: `direct_operator!` = the shared `immediate_operator!` with `admit_direct` and `direct_route_bytes`.
- The 62 `immediate_operator!` uses in shapes, paths, style, arrange, inspect and label are now `direct_operator!`.
- Tests: the law (`immediate_operators` is empty) and a table (`🧪️tests/🧫️fixtures/☝️direct/🔣️.json`): announced job result equals `evaluate`.

## Special routes

The staged operators (booleans, offset, ...) run one computation in `evaluate` and in the job, so the job cannot refuse an input that direct evaluation accepts (only grants can refuse admission). No `admit_with_direct_route`, no `surrender_input`, and therefore no refusal table rows.

## Verification

The list of `apply-all.sh` was applied to a scratch copy with `-F0`: only `08-localized-names` was rejected (7 files outside the draw extension). `15` applies on top. Edited Rust parses with rustfmt. Nothing compiled or run.

## Open: not 2D-only, so not changed

- `math`, `logic`, `primitive`, `list`, `dictionary` still use `immediate_operator!`; switching that macro (`🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗃️operators/✍️authoring/🦀️.rs`) to `admit_direct` would cover them all and make `direct_operator!` redundant. It needs their tests reviewed.
- `📝️text/⏱️work/🦀️.rs` calls `OperatorPlanAdmission::immediate` on one branch.
- `🏗️bim` (3D's) calls it in `Runner::step_plan`.

## Reviewer, please check

Compile; `📡️text/🧵️invoke` and extension-guest tests with draw operators now admitted as jobs (turn counts).

## Review by reading (second worker): no compile error found, patch unchanged

- Draw hunks of `02a`, `02`, `03`, `10`, `15` apply with `-F0` to a scratch copy of the draw extension.
- `direct_operator!` matches the `Operator` trait; `admit_direct`, `direct_route_bytes`, `immediate_operators` are re-exported by 3D's `170`; unit operators need no retirement methods.
- 70 table rows = 62 `direct_operator!` + 8 `staged_operator!`, no missing or duplicate name, no `immediate_operator` left in draw.
- Law: the auto-registered `draw.draw.drawing` schema component refuses the unfunded probe, so it does not count as immediate. Imports and test helpers exist.
