
## ⚖️ Lines of other machines absent from ours: settled (no file edited)

All six are deliberate; accepted in `check-outgoing-reviewed.json`.

| File | Verdict | Reason |
|---|---|---|
| journeys `🌀️generation2d/🧪️tests/📚️examples/🟦️.ts` | deliberate | The probe moved unchanged to `🧪️tests/🔬️canvas/` (same canvas choice, sampling, four edges, contrast < 4 and null failure, same surface id); only the error text now names the size. |
| generation2d `📤️export/…/🎨️svg/🔖️1.1/✳️any/🦀️.rs` | superseded | Their one call to the shared drawing export is replaced by the writer over kernel scenes, keeping transforms, gradients, clips, dashes and text (`generation2d-fix-export.md`). |
| generation2d `✏️editor/📤️svg-file/🦀️.rs` | superseded | Their import line is a subset of ours (ours adds `ActionArgOption` for the format choice). |
| `◻️2d/🧱️regions/🦀️.rs` | superseded | Offset now unions the input first and runs on the merged regions, so their per-operand flag `regions.len() > 1` is moot; refusals are typed, en and de. |
| `🌊️flow/🖍️drawing/🧱️kernel-impl/🦀️.rs` | moved / superseded | Boolean driver, `MAX_OPERANDS` and magnitude are in `🔀️boolean`; input checks are in `🚨️refusal` (typed, en and de, plus range bound); translate/rotate/scale go through `transform`, which composes step·existing; clip and operand logic unchanged apart from size-adaptive tolerance. |
| `🗑️delete-widget/🚫️removes/📸️snapshot/➡️after/🔣️.json` | superseded | Theirs keeps synapse `link-ab`; the decided rule removes the widget's synapses, matching the case's diff fixture. |
