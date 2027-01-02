# Keyboard focus during Draw recovery

The recovery command used to disable its own DOM button while busy. Chromium 156 and WebKit 27.2 both dropped focus from a disabled active button on the next frames. They retained focus on a button marked with `aria-disabled`. Draw now uses that state for the in-flight Save as file or Open as a copy button and keeps the existing single-operation guard. The other actions stay disabled. When a recovery operation returns to the same editor, a keyboard user can continue from the same control.

The mounted accessibility regression reproduced the native disabled state before the change (`20270101T050243816Z-37927-1bw8js`). A separate real-browser fixture reproduced the blur and checked the ARIA behavior after two frames (`20270101T050305095Z-53064-su5ge7`). The 19 save-state cases (`20270101T050317661Z-61659-1i1hud`) and 26 mounted twin-document cases (`20270101T050323990Z-66305-wfakw0`) passed. The isolated Vite source witness recorded the current component and its localization (`20270101T050323989Z-66306-03jxtp`).

The staged Pages probe now invokes Save as file with Enter and checks focus after its activity settles. The production candidate was absent during this work, so that assertion remains to be verified in the full app. The separate pattern-preview work remains in progress.
