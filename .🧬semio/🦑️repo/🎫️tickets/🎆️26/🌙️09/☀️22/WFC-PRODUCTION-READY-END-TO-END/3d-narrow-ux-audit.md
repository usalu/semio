# Grid3D and WFC3D narrow-display source audit

## Actionable finding

Grid3D's `change-rule` action form (`✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧱️grid/🦀️.rs`, lines 237–243) explicitly says empty tile fields preserve existing values, but silently initializes direction to RIGHT and allowed to true. The action bridge (`✏️editor/🦀️.rs`, lines 335–340) always supplies those values; `🧬️schema/🧬️mutations/🔀️change-rule/🔺️diff/🦀️.rs` patches the existing direction and allowed flag to the supplied values. For example, changing only a tile of a TOP forbidden rule without manually correcting the other controls also turns it into a RIGHT allowed rule. This is viewport-independent but especially easy to miss in a long form on a narrow touch display. A bounded fix is to prefill those controls from the addressed rule, or support explicit optional keep semantics for both fields through form, bridge and mutation, with a neutral fixture exercising TOP/false preservation.

## Historical findings rechecked

The old WFC3D audit's missing elevation, depth and forbidden-rule controls is obsolete: graph actions currently declare z and depth, and the create-rule form includes an allowed toggle. Its former read-only preview claim is also obsolete: preview now declares selectable slot IDs and orbit camera state. Grid3D exposes bilingual typed form labels, rule editing and tile label/shape controls; the old absence claims do not describe the current tree. The shared World3d host detects unavailable WebGL, displays a localized fault notice, watches context loss, and has touch gesture controls; source inspection alone cannot establish successful WebGL rendering or layout usability on an actual device.

This was a bounded read-only source audit. No browser viewport, accessibility or native tests were run; absence of other findings is not a certification of touch UX.
