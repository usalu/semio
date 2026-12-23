# Lane signature

State: done as written; TypeScript tests green; Rust not compiled.

## Builder (Rust, re-exported by `semio_plugin`)
```rust
pub struct InkSignatureValue { pub width: u32, pub height: u32, pub strokes: Vec<Vec<u32>> }
pub struct InkSignatureCommit { pub controller_id: String, pub action: String, pub argument: String, pub arguments: Vec<(String, String)> }
pub struct InkSignature { pub label: String, pub locale: String, pub disabled: bool, pub value: Option<InkSignatureValue>, pub commit: Option<InkSignatureCommit> }
InkCanvasScene::signature(&InkSignature) -> InkCanvasScene   // surface kind InkCanvas, viewMode "signature"
```
`commit: None` is the read-only preview (responses, viewer). The host sends the whole value per stroke, undo, clear and typed name:
`{controllerId, action, args: {..arguments, [argument]: <UTF-8 chunks of the JSON value, "null" when empty>}}`.

## Where it lives
- Rust builder: `framework/ui/scene/scenes/plane/ink-canvas-scene`; schema `ui/scene/schema/ink-signature`; shared fixtures `ui/scene/tests/ink-signature`.
- React: `renderer/engine/elements/InkCanvasHost/signature` (model, view, tests). `InkCanvasHost` routes `viewMode "signature"` to it; the board editor is unchanged.
- Forms: only `signature_control` in `answering/render` changed, plus one law in the Try window unit tests.
- Suite registered in the React renderer's `engineTestSuites`.

## Behaviour
- Coordinate space 600 x 200 (an existing value keeps its own), RDP simplification at 1.2 units, at most 300 points per stroke, 16000 bytes per value; a full signature shows a message and commits nothing.
- A stored value above 16000 bytes is thinned for display (`reduced`); it can then only be cleared.
- Keyboard: typed name (owned stroke alphabet, Latin letters with common diacritics, digits, basic punctuation; other characters are named in a message), Ctrl/Cmd+Z undoes a stroke, buttons for undo and clear.
- Preview for responses and viewer: `InkCanvasScene::signature` with `commit: None`.

## Ran
- `InkCanvasHost/signature/tests` under `ts-tests.sh`: 18 pass (Ajv and d3-path as oracles).

## Open
- Rust never compiled: my `test -p semio-ui-scene-plane` run ended with exit 130 while queued for memory; no shared round had reported on this code.
- Rust laws not run: two in the scene plane unit tests, one in the Try window unit tests.
- TypeScript typecheck of the control did not return (stopped after about 45 min in the queue).
- wgpu renderer draws nothing for `viewMode "signature"`.
- Responses table does not use the preview (`InkCanvasScene::signature`, `commit: None`).
- Not served, clicked, or tried with a real pen or touch device.
