# OS History and Window Native Fix 2026-12-04 (interim)

## 1. `semio-os-history` source boundary

Root cause: the boundary is a deliberate, enforced policy (`admitCargoSourceBoundariesV1` in `native-build/📥️source/🎟️admission/🟦️.ts`). The effective limit is `min(policy, manifest rust-source-boundary)`, so the `maxSourceBytes = 270336` override in the history manifest can never raise it; it was inert. Only the test unit (`lib[cfg(test)]`) exceeded the limit: build unit 5 files and 131,282 bytes, test unit 24 files and 266,385 bytes of 262,144. Reproduced with `hist-closure.py` (wraps `source-boundary-audit.py`).

Fix: the clean split along the domain taxonomy, following the existing `os-history-record-decode-tests` precedent. The tests of the `🛬️decode/🗂️file` subtree (file 26,269 bytes, frames 7,978, deflate 7,092, plus fixtures) move to the new companion crate `semio-os-history-file-decode-tests` at `🛬️decode/🗂️file/🧪️tests/🧿️companion/📦️packages/🦀️rust`. They are mounted unchanged through `#[path]` and reach the production crate through its public API. The three `#[cfg(test)] mod tests;` mounts were removed from the production modules. No limit was raised.

Registered in: root `Cargo.toml` members, `📋️build-owners.json`, new `📋️project.json`.

## 2. `semio-framework-job-native-turn` E0425

The failing log run was a snapshot from before `handback` existed; the live tree defines `handback` (`🌱️birth/🦀️.rs:85`). Verification by compile is pending (see status).

## 3. Window native tests

Pending. Notes below are filled when the live runs complete.

## Verification so far

- `semio-os-history` lib: 57 passed, 0 failed, no source-boundary refusal (run `hf-companion4`).
- `semio-os-history-file-decode-tests`: first compile found 10 private-access errors; fixed with public read-only accessors `RetainedHistorySourceDecode::phase()` and `RetainedHistorySourceFrames::verified()` (tests call the accessors), plus explicit imports (`RetainedSourceDictionary`, `ErasedSnapshotRetirement`). Result 5 passed, 1 failed: `staged_history_birth_retains_original_source_and_pays_each_partial_close` used a `usize::MAX`-item grant that the finite fixture wallet now refuses; the test grant was made finite (2^30 items, 2^62-1 capacity/release). Re-run pending (queued behind the shared scheduler).
- Cargo.lock is updated by cargo/repo itself (it changed during the runs).

## Status

Blocked for a long stretch on the repo tool itself: another agent's in-progress edit of `🏗️build/📸️checkout-snapshot/🟦️.ts` read a schema `ReusePolicy` that did not exist yet (fixed upstream at 21:05), then the edit-health gate waited on another agent's broken edit.
