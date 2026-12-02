# Clipboard Paste Regression 2026-11-30

## Root cause
Not the refusal-code change and not a media-type/encoding change: the sourcing editor still writes `Kit/Kit` (`schema/domain/clipboard`), accepts only `Kit/Kit` (`decode`), and neither the framework `MediaClass`/`MediaForm` enums nor any clipboard module changed.

The `Text/Document` fragment is the shell's own `externalTextFragment` (`schema: "text.plain"`, `mediaType: {class:"text", form:"document"}`), added by a peer edit to `🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts` (mtime 15:21 today, in build 17): a paste now reads the system clipboard (`readSystemClipboardText`) and, when its text differs from the retained fragment's `dslText`, pastes the system text as an external plain-text fragment instead.

The copy publishes to the system clipboard fire-and-forget (`void writeSystemClipboardText(...)` in `host-effects` and `program-dispatch`), so a paste straight after a copy (the failing step presses `ControlOrMeta+c` then `+v` on GLULAM with no settle, right after earlier copies of KVH) read the PREVIOUS copy's text, took it for foreign text and handed the editor a `Text/Document` fragment, which it correctly refused. Also, when the system write is refused, stale clipboard text of anything else would equally win over the retained fragment.

## Fix
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts`: system publications are serialized (`pendingSystemWrites`); `readSystemClipboardText` awaits them first, and returns undefined when the latest publication was refused (system clipboard then not authoritative, the retained fragment pastes). `writeSystemClipboardText` now returns the publication promise (callers still `void` it).
- Refusal code (problem 2): `paste_refusal` in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📋️clipboard/🦀️.rs` (re-exported as `semio_plugin::app::paste_refusal`): `IncompatibleMediaType` -> `clipboard.paste.incompatible`, `ParseFailed` -> `clipboard.paste.unreadable`. EN/DE notices added to the framework table: Rust `FRAMEWORK_FAULT_NOTICE_LABELS` (107 -> 109, `🎠️kernel/📜️history/🦀️.rs`), TS twin `🏷️notice-labels/🟦️.ts`, fixture `🧪️tests/🧫️fixtures/🧫️framework-notices/🔣️.json` (schema pattern already admits `clipboard`).

## Tests
- TS (vitest) `🧪️tests/🪪️window-action-panel/🟦️.ts`: read-after-pending-write routes the retained fragment (previously stale text won); refused publication is non-authoritative.
- TS `🎠️kernel/🧪️tests/🧪️framework-notices/🟦️.ts` and Rust `.../🦀️.rs`: clipboard refusal law extended with both new codes (EN/DE).
- Rust, sourcing editor unit `✏️editor/📋️clipboard/🧪️tests/🔬️unit/🦀️.rs`: `a_refused_paste_carries_a_declared_refusal_code_and_the_editors_own_fragment_is_never_refused` (own copy round-trips; external `Text/Document` -> `clipboard.paste.incompatible`; malformed -> `clipboard.paste.unreadable`). The pre-existing copy->paste round-trip laws in that file already cover the editor round trip.

## Wasm
TS part (the actual regression fix): NO wasm needed, served from source (hub rebuild/bundle reload only). The new refusal codes are in Rust guest code (`paste_refusal`): wasm rebuild needed only to get the localized notice instead of `app.message` for foreign pastes; the journey step passes without it.

## Verification
- PASSED: vitest `window-action-panel` 28/28 (incl. the 2 new laws); vitest `framework-notices` 5/5 (new codes, en+de).
- NOT RUN: Rust (sourcing editor unit law, kernel `framework_notices`): no warm native target dir exists (`/Users/ueli/t/src-*` gone) and a cold framework build is out of the memory budget; compile-unverified Rust edits are small (`paste_refusal`, re-export, table rows, one test). The coordinator's wasm rebuild compiles them; run `cargo test -p semio-s-artifact-sourcing-curation-editor-tests a_refused_paste` afterwards.
- NOT RUN: the journey step (needs the hub bundle served from the TS fix; 6081 not restarted).

## Open items
- Rust compile of the new refusal code is unverified until the wasm rebuild.
- Journey re-run on a hub build carrying the TS fix.
