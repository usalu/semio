# 🔭 Viewer Mount Investigation 2026-11-29

- The chord `mod+alt+v` (probe `react-journey-probe.mjs:622`) maps to `playground.navbar.roles.viewer` (keybinding context `🟦️.tsx:200`, Rust `window-actions-and-commands/🦀️.rs:31`). It switches the role to `AppRole::Viewer`.
- `switchToSessionRole` (`📐️layout-hotkeys/🔸️apply-named-layout/🟦️.ts:107-124`) and its Rust twin (`📨️dispatch-app-switch/🦀️.rs:271-281`) return silently when there is no session, app or target.
- The registration is fine: the viewer appears at `🌎️hub/🧩️compositions/🌀️procedural/🦀️.rs:118`, and `procedural-view-preview` matches the probe's `VIEW_PREVIEW`.
- Contradiction: run-c `results.json` row 1-boot records `viewerMounted: true, generateMounted: false`, while the journey note says the opposite. Re-check this on the next run.
- Likely cause: the starved lifecycle admission keeps the session from opening, so the role switch does nothing.
- Product risk: the React matcher compares `event.key`. On macOS, Option+V yields `√`, so Alt chords never fire. Match on `event.code`.
- Fixes:
  - Surface the silent returns as a notice.
  - Match Alt chords on `event.code`.
  - Unblock lifecycle admission (the requester idle-turn work).

## Results 2026-11-29 (fixes applied)

- Key matching: React `hotkeyEventKey` (`🕹️control-keybinding-context/🟦️.tsx`) matches `event.code` (KeyX, DigitN) when Alt is held, else falls back to `event.key`. The Rust twin had the same flaw (winit `logical_key`); `ui_host::key_event_dispatch_string` (`🖥️host/📡️event/🦀️.rs`) now uses `key_without_modifiers()` when Alt is held, wired in `🚀️native-winit-app/🦀️.rs` (native only, not compiled).
- Language-agnostic fixture: `🕹️control-keybinding-context/🧪️tests/🧫️fixtures/⌨️alt-chord-macos/🔣️.json`, driven by the component test.
- Silent role switch: new shared reason `role-switch-unavailable` (en/de, plus vectors) in `📣️replay-refusal/🔣️.json`. React `switchToSessionRole` and the Rust `switch_to_session_role` (new `ReplayRefusalReasonV1::RoleSwitchUnavailable`) show it as a warning notice. The Rust side is not compiled.
- Tests via `repo test-file`: `control-keybinding-context` component test 11 passed; `🚪️replay-open-artifact` 9 passed. No Rust build was run.
