# Shared resize handle recovery

The live Panel and WindowPane both required the absent shared `↔️ResizeHandle` primitive. The held 56bd source preserved the previous inline owners and their placement convention: side-anchored surfaces expose the canvas-facing edge, and centered surfaces expose both edges at twice the pointer delta. The shared primitive uses the existing pointer-drag host, clamps to the supplied bounds, reports pane drag activity, and exposes labelled keyboard-operable separator controls. The Panel caller retains the handle inside its body stack.

The language-neutral JSON cases and schema exercise the actual component through React and jsdom; Ajv validates the fixture and SQLite independently computes edge movement. Native Bun passed 1 test / 29 assertions, covering placement, centered multiplier, limits, keyboard End, accessible identity and pointer lifecycle. This is a lightweight native fallback, not the managed Vite build.
