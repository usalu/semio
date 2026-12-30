# Gradient pointer and keyboard ownership

While a gradient pointer drag was held, Enter or an arrow replaced its live pointer draft with a keyboard draft. Releasing then dispatched a gradient from the layer centre instead of the point pressed: the mounted red run `20261228T152000875Z-57015-pv3xpm` observed start x=32 or 33 instead of 2.

The gradient tool now consumes unmodified activation and arrow keys while its pointer owns the drag, keeping Escape and modified shortcuts on their existing paths. A Space press during the held gradient no longer creates a deferred keyboard tap. The existing language-neutral tool-gesture fixture and an independent `gl-matrix` coordinate calculation check the result. The focused JSDOM witness passes 3/3 (`20261228T152036228Z-61411-7izxi0`), and the existing mounted gradient cancellation, keyboard and drag tests pass 7/7 (`20261228T152054350Z-63532-t129yw`).

Production file: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🟦️.tsx`; new test: `✍️editing/🧪️tests/🌈️gradient-held-key/🟦️.tsx`; config `gradient-held-key.vitest.config.ts`. No browser, B or Pages work was performed.
