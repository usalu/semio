# 🧾 DWG proxy graphic loss guard

Typed entity import previously skipped preview graphics and then saved without notice. The object reader now emits a missing-content notice for every successfully decoded entity with a graphic, including BLOCK, INSERT and VIEWPORT. The typed body remains available for rendering and editing. The snapshot records the precise missing-content kind, and the native writer refuses snapshots with missing content until the caller explicitly removes the markers for a lossy copy.

The neutral extended fixture supplies graphic bytes and the missing-content kind. The regression constructs a graphic-bearing MTEXT from an encoded record, checks typed import, notice and refusal, and checks the written input with acadrust. A second test checks explicit loss acknowledgement and acadrust readability. Older-version tests explicitly discard missing content before checking the lossy copy.

Validation: the targeted `repo test-rust` request is queued behind machine capacity; no compilation or test result is available yet. Proxy graphics are not preserved in typed snapshots; a deliberate lossy copy discards them. Full preservation requires schema and all representation surfaces to model this data.

## Specialized BLOCK path

Added `block_with_graphic_remains_typed_and_marks_loss` using the existing neutral graphic fixture and acadrust reader. It checks the specialized BLOCK decoder retains its typed body and marks the omitted graphic before refusing export. The exact test is queued through `repo test-rust`; no result is available. Machine capacity showed -1324 MB headroom and 10 waiting requests.
