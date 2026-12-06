# snapshot-changed digest refusal

## What the error is
`snapshot-changed: {} {"why":"digest","size":48332800,...}` comes from the stream loader (`closure/🍞️bun/🟦️.ts`, `changedFile`). The 48,332,800 bytes are not a lane file (`~/.l/*/s/repo-N`): they are the implementation closure text (JSON of captured sources) the loader reads in its eval bootstrap.

- Facts without `attempt` mean the descriptor branch (inherited fd 3 or 4: owned auxiliary socket/pipe or regular file), not the private file branch of the graph farm (`SEMIO_GRAPH_WORKER_SNAPSHOT`, whose facts carry `attempt` and which already retries 3 times).
- The loader read exactly `size` bytes and the SHA-256 differs from the digest argument. Lane directories are not involved: the bytes come from the parent process (`runOwnedCommand` auxiliary input) or from a fresh `semio-source-<pid>-*` temp dir that is unique per call.
- 48,332,800 = 11,800 x 4096, a whole number of pages, which is how a stream cut by a dying or cancelled writer looks (kernel pipe buffers drain in pages). The writer (parent) was under memory pressure in the failing run (166 MB short, three other builds, graph slice worker waiting 90+ s). Under memory-cap termination of the parent the child sees EOF early and reports a digest mismatch. A 48 MB socket write under delayed reader reproduced no corruption with the pinned Bun (checked in scratch), so the suspected writer is early close, not partial writes.

This is the most likely cause; it is not proven, because the old message carried neither the source nor the writer. Nothing rewrites a snapshot in place in the code paths read: file snapshots live in per-call temp dirs, farm images use `wx` private files.

## Changes
- Loader facts now name the `source` (path or `descriptor N`), the `writer` pid (parent) and `writerAlive`, so the next failure shows who ended the stream (`closure/🍞️bun/🟦️.ts`).
- New `withRecapturedSnapshotV1` (`closure/🚪️command/🟦️.ts`): a command whose loader printed the snapshot refusal is reported in English and German (catalog code `snapshot-recapture`, with source, bytes read, writer and attempt) and run again from a fresh capture, `Policy.snapshotAttempts` = 3 times. The loader refuses before any command body, so a retry repeats no side effect. Other failures and the last refusal propagate.
- Used by `executeCapturedBuildSourceV1` (recaptures, re-materializes the native snapshot per attempt) and `runAdoptedCapturedBuildSourceV1`.
- The pre-authentication loader line stays a machine token by design (the catalog is only readable after authentication); the localized text comes from the parent.

## Tests
`closure/🚪️command/🧪️tests/🔁️recapture/` with `🧫️cases.json`: retry-then-ok, no retry on foreign failure, last refusal propagates, report text in both languages, and the real loader fed a truncated stream (facts name `descriptor 3` and the writer). Pass with the repo-pinned bun. The existing stream test for pipe/file transports still passes. `command/🧪️tests/🟦️.ts` "captured command projects ..." fails independently: it looks for `executeCapturedBuildSourceV1` in `command/🟦️.ts`, but the function lives in `🏃️execute/🟦️.ts` (concurrent refactor, not touched here).
- `command/🧪️tests/🟦️.ts` "captured command projects ..." now reads `executeCapturedBuildSourceV1` from `command/🏃️execute/🟦️.ts` and injects its moved dependencies (native materializer stubbed to closure path); `bun test` green (2 pass, 0 fail).
