# Managed Requester Diagnostic Capture, 2026-12-02

`managed-requester-capture.ts` bridges a finished managed Cargo JSON log to an isolated diagnostic runtime. From the repository root:

```sh
T='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END'
repo tools exec --light bun -- "$T/managed-requester-capture.ts" "$T/🗑️generated/codex-components-2026-12-01/requester-tessellation-wire-2026-12-02.log" wire-20261202
```

Run only after the managed log has finished and closed. The label must be unique. The script streams the log; requires one reported snapshot prefix, one exact requester package and cdylib target with one prototype wasm32-wasip2 artifact, and one successful later `build-finished`; rejects an incomplete final line or changing log. It copies the artifact under `🗑️generated`, compares SHA-256 and source metadata, calls the existing diagnostic materializer, records each resulting core size and hash, then calls the existing evidence-only installer into an isolated runtime. The installer verifies the descriptor, all cores and publication bytes. Neither a canonical component receipt nor source index is emitted.

The recorded snapshot is the log's reported prefix, not independent authentication of a complete source manifest or immutable snapshot. The diagnostic evidence explicitly lists both missing full snapshot verification and compiler source witnesses. It names no verified source root. The helper does not establish that the copied artifact includes later live changes; inspect the captured snapshot and validate the served core hash in the browser. A unique output avoids stale files and preserves failures for inspection.

The focused Bun tests initially failed because the implementation was absent, then passed 2 tests and 11 assertions for success and refusal cases, including inconsistent-snapshot wording, incomplete/failing logs, duplicate targets, wrong package/profile, and bad order. A streaming read of the previous 52.7 MB successful managed log selected snapshot prefix `dfda77ae4b04` and the expected prototype requester path. The current running build and its log were not modified; this audit did not execute materialization or the installer.

## Mixed Cargo and rustc output

Running the capture CLI on the active managed log initially failed before reaching the terminal record check. An independent Python JSON scan identified 28 truncated rustc diagnostics and one truncated rustc future-compatibility report among 647 complete Cargo artifact rows. None of the 29 corrupt lines contained a raw Cargo artifact or terminal record. The capture now tolerates those known stderr envelopes while refusing broken or spliced Cargo evidence. The test reproduced the refusal before the fix and all three capture tests now pass with 14 assertions. Replaying the live log reaches the expected refusal for missing terminal success and requester artifact. No capture was staged. The requester and its tests remain live; publication and normal browser acceptance are still open.

## Retain before materialization

After the successful log closes, `repo tools exec --light bun -- "$T/managed-requester-capture.ts" --raw-only "$LOG" <unique-label>` retains the exact selected Wasm and `raw.json` under `🗑️generated/managed-<unique-label>` without launching the materializer. Later, `repo tools exec --light bun -- "$T/managed-requester-capture.ts" --resume <unique-label>` validates the retained length and SHA-256 and uses that copy, independent of the original lane or log. The original two-argument command retains and materializes in one invocation. Existing capture or materialization paths are refused, including incomplete previous attempts; use a new label rather than overwriting them.

The focused Bun suite was red before the verifier existed and now passes four tests with 17 assertions, including tampered bytes and mismatched metadata. A separate synthetic CLI run captured a tiny fake Wasm from an exact matching successful log, refused a duplicate label, and refused a tampered resume before launching materialization. No real materializer, installer, browser, or build was run. The metadata and retained bytes are local diagnostic records, not an authenticated source witness or canonical receipt; independent modification of both cannot be detected by the stored hash.
