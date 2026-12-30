# Dashboard web review

The running dashboard at http://127.0.0.1:7820 uses the framework palette, UI stylesheet, emblem, declared cursor assets and fonts. Fonts, cursors and the emblem load from the workspace catalog. CSS is compiled into the binary. Session preferences cover system, light and dark appearance, language and the width of the activity pane.

The desktop overview uses horizontal navigation, a fixed status and history footer, an independently scrolling machine table and a resizable activity pane. Drag or use arrow keys on its separator. Double-click or press Enter to reset. All events shows untruncated event bodies. Narrow screens stack the panes. Tables scroll within their region.

## Verification

- Rust dashboard package tests passed, including stylesheet projection.
- Chromium and Ajv verified the English and German workflows, appearance, keyboard resizing, snapshots, prompt, dev server, process and cache controls with fixture data.
- The live Chromium check visited overview, events, history, topology and machine detail, dragged the activity separator and switched to German dark mode at phone width. It checks asset responses and page errors. Live control actions were left untouched.
- The local worker resumed telemetry after restart. Power is unavailable on this host. The open Swift app is a macOS preview. Actual iOS execution remains unverified because the iOS SDK and Simulator are unavailable.
