# Defects of earlier merged stages found while building integration-7

One. Fixed in `Z/integration-7`. The review of `drawings/chart.rs`, `drawings::plan` and `Change::diff` found no defect (by reading).

## Window-scope law uses two names it does not import

File: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/⌨️window-scope/🟦️.ts` (LF in `Z/integration-6/tree`, live is CRLF).
The law throws `ReferenceError` on `YIELDING_SHELL_CONTROL_IDS` and `yieldingShellChordsV1`.

Exact old text:

```ts
  reservedShellChordsV1,
  resolveKeybindingTargetWindowV1,
```

Exact new text:

```ts
  reservedShellChordsV1,
  yieldingShellChordsV1,
  YIELDING_SHELL_CONTROL_IDS,
  resolveKeybindingTargetWindowV1,
```

In integration-7 the constant is `YIELDING_SHELL_CONTROLS` after the rebase, so do not copy this text there.
