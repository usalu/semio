# Segmented choice accessibility

The current renderer already returns no native label target for segmented selects in `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎛️control-port/label-target.ts`. Field renders a span in that case, the radio group refers to its label, and each option has a distinct DOM id. The focused DOM test confirms that this existing behavior gives the group the question name and each radio its own option name.

The regression test in `🧰️framework/🔨️modules/🖱️ui/🧱️elements/📝️Field/🧪️tests/♿️control-state/🟦️.tsx` now uses the real `fieldControlAssociation` decision instead of hard-coding a null target. Its language-neutral cases live in `🧰️framework/🔨️modules/🖱️ui/🧱️elements/📝️Field/🧪️tests/♿️control-state/🔣️.json`; `dom-accessibility-api` computes the independent accessible-name oracle.

`repo test-file` for the test above passed all 14 tests on source snapshot `sha256:0ca01801b980`, receipt `20261226T142351638Z-2349-w0btff`.

Live-source focused rerun using the existing lane-a11y-vitest.config.ts passed 14 of 14 tests (20261228T095250807Z-14387-i214s0). This is jsdom accessible-name coverage, not a served browser or screen-reader run; no source changes were required.
