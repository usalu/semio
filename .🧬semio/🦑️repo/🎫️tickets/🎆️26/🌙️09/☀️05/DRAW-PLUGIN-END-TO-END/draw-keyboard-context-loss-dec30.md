# Keyboard-held gesture on canvas context loss

The previous canvas context-loss handling only knew physical pointers held by WasmCanvas. A mounted cursor and real JsonLayersCanvasSession demonstrated that a keyboard-started pencil gesture remained held when its own canvas lost context; a second canvas held an independent physical pointer (red 20261230T024614343Z-6245-7035u4).

WasmCanvas now notifies its owning host when its context is lost, indicating whether it already interrupted its own physical pointer. Canvas2dHost forwards this to its keyboard cursor. If the keyboard button is held, the cursor invokes the existing session interruption unless the physical path already did so, then clears its own held state. The callback is kept in a ref so cursor rerenders do not reattach the canvas.

The targeted mounted renderer/cursor/real-session case passed (20261230T024650573Z-28709-cajktu): the pencil lane settled, one up retained the sampled endpoint, and the other canvas's input was not interrupted. The neutral fixture is schema validated and SQLite checks its expected release count. Additional same-canvas physical/keyboard deduplication and real-host callback-wiring tests were added, but the subsequent full renderer run (20261230T024737648Z-57675-xobbul) was terminated by the host memory warden at the swap danger ceiling before tests ran. Those two new tests remain unverified; no retry was attempted under critical pressure. No actual browser, device or heavyweight build ran, and durable publication is not proven.


The two previously pending focused cases subsequently passed with one worker in run 20261230T024845359Z-2182-k24gmn: same-canvas physical and keyboard interruption calls the session once, and the mounted Canvas2dHost forwards context loss to its keyboard owner. No product changes, browser or build were needed for this verification.
