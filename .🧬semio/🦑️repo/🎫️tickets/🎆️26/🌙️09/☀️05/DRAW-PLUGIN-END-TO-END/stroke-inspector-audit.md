# Stroke inspector audit

- Correction: the earlier concern about an explicit solid `stroke.paint` was invalid. Schema validation rejects this representation; solid stroke color is held in `stroke.color` with `paint` absent (`🧬️schema/✅️validation/🦀️.rs:103`).
- The signed journey's fallback stroke-enabled toggle is the third row of the stroke window (`properties/🦀️.rs:534`). The window kit guarantees only the first row materializes (`window-kits/🌳️tree/🦀️.rs:495`); under constrained viewport grants the test must scroll or seek the row, or use a fixture with an existing stroke.
- The select locator matches `SelectTrigger` and its data key (`Interpreter/✍️input-views/🟦️.tsx:642-645`); the stop color key is on the visible wrapper (`:520-535`). Apply is a tree item, and the English and German labels match terminology. The argument bridge handles the stroke command's type, color and numeric overrides (`🌉️args-bridge/🦀️.rs:34-56,145-156`).
- `repo limits` reported no near or over limits for the inspector source. This was a source review; no build or runtime test was run.
