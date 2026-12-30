# Picture replacement follows the document revision

The editor passes the mounted document identity and its canonical content revision in the picture picker request. The shell keeps those fields with the selected file. The editor compares them with the current operation before decoding the file or resolving an image index or material slot. A stale selection shows an English or German message asking the user to choose the picture again. A document edit, including an unrelated edit, invalidates the selection. View changes can proceed without invalidating it.

## Verification

- The language-neutral fixture covers eight combinations of revision, document identity, missing fields, detached use, and ordinary model imports. The Rust leaf harness compiled the current request and validation functions and checked the expected revision encoding against Python.
- The shell test passes the captured fields across the production import dispatcher. All 15 tests in the focused browser transport suite passed.
- The Rust parser accepted the four changed implementation files and the native test.
- The packed Pages smoke scenario opens a picker, commits a position edit while the chooser waits, and checks that submitting the old selection leaves both image payloads intact. Retrying in the new revision must update the visible thumbnail and the exported source image while preserving the other image and the position edit. The glTF-Transform and Khronos validator oracle passed independently on these three export states. Both Pages scripts parse.

The mounted native test and the packed Pages scenario still require the current-source release candidate. Build admission remains blocked by local memory pressure and the fleet lacks an eligible runner. The guarded staging job continues to wait. The Pages checkout contains its setup files.
