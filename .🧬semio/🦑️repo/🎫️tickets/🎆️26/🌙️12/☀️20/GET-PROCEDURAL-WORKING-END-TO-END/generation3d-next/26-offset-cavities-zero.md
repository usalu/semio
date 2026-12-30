# 26 — offset and shell parts (cavities, zero amounts)

Apply after 18. Needs 00-result-notices (the offset crate now depends on `semio-framework-diagnostic`; `Cargo.lock` gains one line).

## What changed
- Offset, rounded offset and draft keep the shell structure, so cavities of a hollow solid stay cavities.
- Offset distance 0, shell thickness 0 and draft angle 0 return the solid unchanged, `offset.amount-zero`. Engine shell no longer pre-refuses zero; engine fixtures and the selected-solid-scope api test follow.
- `OffsetAdjustment::notice()` puts every offset/shell/draft adjustment on the shared contract.

## Refusals kept
`shell.open-boundary`, `shell.no-face-kept`, negative or non-finite amounts, thickening by 0 (no solid). Shelling an already hollow solid still merges its boundaries into one result shell pair, as before (needs a multi-solid result; not done).

## Still to wire
`adjustments()` of `OffsetSolidJob`, `ShellJob`, `DraftJob` is not yet read by `BrepOperationJob`, the one-shot functions, the flow `brep` operators or generation3d `brep.feature.{offsetSolid,shell,draft}`: each has to map `adjustment.notice()` into `with_notices`.

## Verdict needed
Nothing compiled or run in Rust.
