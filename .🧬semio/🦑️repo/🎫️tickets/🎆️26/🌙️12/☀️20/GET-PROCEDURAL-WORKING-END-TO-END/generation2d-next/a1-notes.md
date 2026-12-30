# 🧪️ A1: test repairs on top of stack A

Basis: the 115 patches of `generation3d-next/apply-all.sh` applied with `patch -F0` to a scratch copy. Checked by reading; nothing compiled or run. Live sources untouched.

## 1. generation2d `📤️svg-file` tests: not broken
- The 2 tests read the app manifest, `EXPORT_FORMATS`, the tool id lists, the publication contract and the proofs. All still exist after A and match `🔣️.json` (patch 01 updates it).
- They never run the export work, so the paged scene read of 14 does not reach them (`14e-notes.md` says the same). The expectation in `14-notes.md` and `TESTS-A.md` is stale.
- No change.

## 2. `🔐️scene-read` tests
`a1-test-repairs.patch` (listed in `apply-all.sh`) moves the runnable test into the mounted `🧪️tests/🦀️.rs`, deletes the unmounted `rectangle.rs` and repairs the mounted text test (`EffectBank` verdicts and wallet, stale-store assertions on `take_source`). Coverage table and commands: `tests-a-answers.md`.

## 3. Receipts of the paged `readScene`
`a1-test-repairs.patch` adds `every_scene_page_receipt_is_the_allocation_its_reader_releases` to the draw extension's unit tests, with the testing allocator as a direct dev-dependency (lock refresh needed). Per page: context receipt = step receipt, nothing released, receipt = bytes freed when the answer is dropped; the sum returns to zero. `readScene` has no close and holds no per-request state, so "close" is the drop of the answers. Not covered: the owner's one-scene text cache (`PAGED`) is retained under no receipt. Added by reading; not compiled or run.
