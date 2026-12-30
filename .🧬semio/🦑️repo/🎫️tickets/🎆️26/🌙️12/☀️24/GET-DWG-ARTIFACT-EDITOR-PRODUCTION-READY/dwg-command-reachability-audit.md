# AC1024 command reachability spot check

No definitely unreachable implemented command was established by this source-only audit. `✏️editor/🎮️commands/🦀️.rs` declares native action IDs and a localized `commands()` catalog with typed arguments; `✏️editor/🦀️.rs:429–431` publishes each catalog command to the app builder. A static scan of declared document actions found the layer linetype action had no literal panel producer outside interaction/dispatch, but it does have a published English/German command with layer and linetype handle arguments (`🎮️commands/🦀️.rs:421`), and the interaction handler parses those handles and applies the edit (`🕹️interaction/🎬️commands/🦀️.rs:271`; `🕹️interaction/🦀️.rs:107–110`). Therefore lack of a Layers panel control is not proof of total unreachability.

The Layers panel shows name, colour and lineweight plus toggles, but no linetype input (`📌️panels/🦀️.rs:317–337`). This is a discoverability/control gap worth a later UI design review, not a confirmed missing command route. A useful browser test would invoke the localized catalog command with known layer and linetype handles, verify the table record changes and persists after save/reopen, and independently exercise both locales. A panel test would check the intended layer linetype control if one is added.

This spot check did not run Chromium, exercise palette argument submission, or prove every declared action is usable in every state. No source was changed.

## Layer linetype panel contract

The existing panel choice emits its selected field as `value`, whereas `set-layer-linetype` reads a numeric `linetype` handle. The selection and current-entity choices also prepend symbolic `bylayer`, `byblock` and `continuous` values. Wiring that choice list directly into the layer action would therefore fail handle parsing. The layer control should draw its labels and decimal handle values from the actual linetype table, display the current layer's record and use the existing journaled action. Give the panel's deliberate `value` binding the same validation as the catalog's explicit `linetype` argument. Check the existing per-select option ceiling so the current record stays visible and drawings with many linetypes can reach later records.

An integration fixture should contain a continuous linetype and two named records, an opened layer and at least one entity inheriting that layer. Verify the localized control labels, a command using handles above JavaScript's safe integer range, cancel or unchanged selection behavior, rejection of a missing record, and the layer's persisted linetype after native save and reopen. The control and command traces were read in `20261228T045101499Z-31472-i3ay6q`, `20261228T045109210Z-31817-qx4upd`, `20261228T045115550Z-32126-d21jum` and `20261228T045121368Z-32316-cc0jfw`.

## Draft neutral fixture

`layer-linetype-panel-contract.json` and the independent `layer-linetype-panel-oracle.mjs` specify a proposed paged control, not an existing panel. The fixture covers known and unknown current values, a handle above 2^53, bounded pages with the current known record retained, later options, explicit and choice arguments, cancel, unchanged, invalid targets, and English/German labels. The draft uses canonical decimal strings and refuses conflicting explicit/choice arguments. Its three-option page and localized wording are illustrative design choices.

After correcting an initial expected page slice, light repo run `20261228T045317575Z-37627-l5981i` passed six projection cases, eight action cases and both locale checks. This independent model verifies fixture consistency only; it does not exercise a product panel, native mutation, browser, or save/reopen.
