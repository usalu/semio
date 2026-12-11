# WGPU Grid Keyboard Parity

The new Sourcing Grid contract is emitted by `world3d_grid_selection_json` in `🧰️framework/🔨️modules/🔌️plugin/🪟️window-kits/🌍️world3d/🦀️.rs`, with `keyboardSelection: "grid"`; the Sourcing unit test checks that marker. React consumes it in `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🟦️.tsx`. A repository search finds no Rust consumer of that field and no equivalent World3d keyboard-selection implementation.

The native/WGPU shell's focused-scene route is `🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/⌨️keyboard/🦀️.rs` around line 485. It dispatches map retry and paint2d keyboard handlers, then generic UI events; its scene-specific mapping does not include Home or End. World3d rendering and instance state live in `🎞️Scenes/🎯️targets/🧊️wgpu/🎨️scene-render-entry/🦀️.rs` and `♾️infinite/🌍️world`; existing World3d selection interaction is pointer/picking based. Thus the marker by itself does not give the new keyboard behavior to WGPU. This is a source audit, not a runtime test.

The smallest parity change is to route focused World3d keys through a bounded World3d handler, opt in only when the scene selection JSON carries the marker and remains interactive, and use the same unique interaction targets and grid ordering/merge rules as the React keyboard contract. The handler must dispatch the existing domain-aware `interactionSelect` through the bounded action queue, retain focus per surface, and expose an accessible focus/announcement equivalent. Preserve unmarked scenes, disabled interactions and existing shell chords. Add neutral shared cases exercised against both implementations, a WGPU focused-scene key-routing/action test including Home/End, arrows, Enter/Space and modifiers, and a real Sourcing WGPU journey verifying selection and Preview follow. No builds or product edits were made.

## Implementation And Verification

The retained native World3d focus route now offers the opted-in grid keys to a per-host cursor. It deduplicates enabled, non-provisional instance interaction IDs in authored order, clamps arrow and Home/End navigation, and publishes the existing bounded `interactionSelect` action with pointer-compatible modifiers. The cursor is retired with the scene. The renderer draws its current label and stages a localized polite status including selected state. Existing shell shortcuts and the open context menu retain precedence; other scene kinds and passive or unmarked worlds are ignored.

The shared JSON fixture now contains a keyboard sequence consumed by the native unit law and a React Testing Library component oracle. The React fixture test passed: one test passed and 25 skipped; jsdom reported its existing canvas `getContext` warning. A retained live-scene/action test was added for native routing but was not run. Native compilation and Rust test execution were intentionally not launched while other builds occupied the machine. A rustfmt parse attempt was blocked by the repository capacity gate and was cancelled. The pinned nightly compiler subsequently accepted the eight changed Rust files with `-Zparse-crate-root-only` before two small follow-up edits; this establishes syntax only, not type correctness. A full real Sourcing WGPU journey and a native accessibility reader check remain unverified.

## Keyboard Focus Investigation

The native implementation is incomplete for keyboard-only entry. `semio-ui-wgpu-events-focus` excludes `UiNode::ComponentScene` from `is_focusable`, so its accessibility focus router does not set scene focus or emit `FocusChanged`. The shell dock Tab ring activates a window without selecting a content node, while `retained_keyboard_focus` requires a published visible content-focus record. The retained target/action test bypasses this missing step and does not prove a keyboard-only journey. A correct fix needs an opt-in scene focusability contract in the shared event crate and a presented-generation-aware way to select the intended scene when a window becomes active; choosing the scene under the window centre could misroute multi-scene windows. No such shared focus changes were made.

The exact extracted Rust navigation and modifier functions passed all seven shared fixture cases in an independent focused check.

## Focus Handoff

World3d scenes are focusable only when their shared scene policy explicitly enables grid keyboard selection and both selection and presentation are interactive. The shell records the selected dock window and traversal direction, waits until its retained tree has a presented generation, and offers the next relevant key to its existing focus router. That router selects the first or last authored content stop; it does not guess a scene by position. The shell publishes focus changes through its existing focus owner, and on a grid stop at the edge of the presented content order it publishes blur and resumes the normal window ring. Cursor status follows the same focus-change lifecycle. Existing content focus, menus, Alt chords, reserved shell chords and unmarked scenes keep precedence.

The shared fixture now also covers opted-in, unmarked, selection-passive and presentation-passive focus policies. Native regression tests were authored for retained-router focus and for a presented shell window receiving Tab, ArrowRight and Shift+Enter without pointer input. These new Rust tests and a real native journey have not been executed because the machine is occupied by ongoing builds; the focused React fixture test passed as reported above. The previous section describes the initial diagnosis and is superseded by this handoff implementation.

The test router does not discover nested `include!` files. The existing package-root dry route confirms the shell regression is owned by `semio-renderer-wgpu-shell-tests-input-1 --lib`. Run the focused native regression when capacity is available:

```sh
repo cargo --store=shared --configuration=prototype -- test -p semio-renderer-wgpu-shell-tests-input-1 --lib presented_grid_receives_keyboard_focus_and_selection_without_pointer
```

This command was not run during the current work.

The pinned nightly compiler accepted the 15 edited WGPU Rust files with `-Zparse-crate-root-only` before final shortcut and passive-state guards and the Alt regression were added. This is syntax evidence only. Existing declarations were manually checked for the presented tree, accessibility generation, document node, focus owner and presence APIs; Cargo type checking remains outstanding.
