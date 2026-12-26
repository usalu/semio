# Version 2 test page: image faults (2026-12-24, 20:15–20:45)

Build: component from `l2n` (frozen 19:10) in the hand-made copy `site-v2q` (old page bundle, `press` and the preview matrix adjusted by hand). Runtime diagnostics on. Images generated in the page.

## Results

| Case | Storage | Result |
| --- | --- | --- |
| Layer, two strokes, reload | localhost:6185 | works |
| 500×500 PNG as first action | localhost:6186 | plugin dies |
| 500×500 PNG into the document with strokes | localhost:6185 | one crash after about 35 s; in a later run stable for over 2 minutes |
| 500×500: undo, then redo | localhost:6185 | undo works, redo kills the plugin |
| Reload after that | localhost:6185 | document does not reopen |
| 128×128 PNG: import, undo, redo | 127.0.0.1:6186 | works |
| Reload after that | 127.0.0.1:6186 | document does not reopen |

## Fault 1: import dies at 256 KiB (cause proven)

`operation output extent at 🧵️operation-wire/🧳️original/🦀️.rs:53:55: current=262144 fragment=64 bound=262144`

The bound was the constant in `🧵️operation-wire/📤️edit/🦀️.rs:81`. geometry replaced it in `l2n` with the output's own maximum (`operation-bound-follows-edit-on-l2n.patch`). Not compiled or tested yet.

Open: why the same import survived once in the older document.

## Fault 2: documents with an image do not reopen (cause open)

`hydration stood still for 30 s in DecodeForward … operation=0 … mutation=Some((false, false, false)) constructing=false output=false diagnostic=None`

Happens with 128×128 (65,536 bytes of pixels) at the first operation. The hypothesis that a payload of over 1 MiB does not fit one turn is therefore refuted. Not tested: reload without undo and redo before it.

## Fault 3: redo of a 500×500 import kills the plugin (cause open)

`original-turn.native-return-refused: authority (invariant-violated)`

Does not happen with 128×128. The full log line can only be collected once fault 1 is fixed.

## Corrections

- "The import crash needs a preceding redo" was wrong.
- "Only large images fail to reopen" was wrong.

## Update 20:50: reload works with diagnostics off

Same stored documents, same build, `SEMIO_RUNTIME_DIAGNOSTICS` removed:

| Document | Result |
| --- | --- |
| 128×128 import, undo, redo | reopens within about 20 s |
| Two strokes, 500×500 import undone, crash during redo | reopens between 20 and 50 s, in the last saved state |

Fault 2 is therefore not a loss of images. Opening is slow, and the diagnostics made it slow enough to pass the 30 s watch, which did not count received bytes as progress (content's finding, `receiving-in-hydration-2026-12-24.md`). Every reload in the table at the top ran with diagnostics on.

Not tested: reload of a document whose current state shows a 500×500 or larger image.

## Fault 4: undo after a reload does nothing (confirmed)

128×128 document, after the reload: Edit > Undo changes nothing, no console message. Suspected: a new actor id on each load (colour).
