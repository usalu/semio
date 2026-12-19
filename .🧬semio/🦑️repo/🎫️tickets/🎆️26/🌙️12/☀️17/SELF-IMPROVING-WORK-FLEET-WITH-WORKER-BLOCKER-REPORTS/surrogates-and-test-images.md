# Lone surrogates in blocker logs and leaked test-sandbox images (g1-server-1053, g1-server-1054)

## 1053: lone surrogate in a blocker log
### Cause
- The readiness reporter (`📣️blocker-report`) and the green-heal / stall texts cut strings with `String.prototype.slice(0,n)`, which counts UTF-16 code units. A cut inside an emoji left `\ud83d`. `JSON.stringify` writes it as the ASCII escape `\ud83d`, which the TS store happily checksummed and appended, and serde_json (Rust) refuses on replay, so every `repo blocker` command failed fleet-wide.
- The Rust replay lost the origin in the store path (`corrupt event log: at sequence 54`); only the payload path named `<origin> at sequence N`.

### Fix
- Shared helper `🚧️blockers/✂️text` (TS `🟦️.ts`, Rust `🦀️.rs`, Python oracle `🐍️.py`, vectors `🧪️vectors.json`): `cutCodePoints`, `wellFormed`, `loneSurrogateEscape`, `wellFormedJson`. Exported from the blockers module (`cutCodePoints`, `wellFormed`, `wellFormedJson`, `loneSurrogateEscape`) and from the crate (`cut_code_points`, `lone_surrogate_escape`, `well_formed_json`).
- Writers now cut by code point: readiness reporter (summary, cause line), readiness supervisor logs and tails, green-heal (summary, cause, progress), green-heal real port, stall command and output lines. The replica stale-report and source-in-flux reporters do not cut strings (arrays only; source-in-flux lives in the readiness reporter).
- Append paths: TS `Store.append` refuses a lone surrogate in id, kind or data (raw or escaped) with `StoreError("invalid")` and leaves the log untouched; `Blockers` sanitizes every free text (`clean`, `required`, evidence) with `toWellFormed()` first, so a report is repaired (U+FFFD) instead of lost. Rust cannot hold a lone surrogate in a `str`, and its `Input` deserialization already rejects one.
- Replay errors: Rust `Blockers::replay` and TS `Blockers.replay` prefix a corrupt store error with the origin (`corrupt event log: g1-m08 at sequence 54: ...`).

### Tests
- `🚧️blockers/🧪️tests/✂️text/🟦️.test.ts` (5): cut vectors (emoji at the boundary, ZWJ, variation selector) equal TS and the Python model; escape scan equals the Python model; store refusal leaves the log untouched; repaired report replays; replay refusal names the origin.
- `🚧️blockers/🧪️tests/✂️text/🦀️.rs` (4, `cargo test -p semio-framework-repo-blockers`: 18 pass): same vectors in Rust; checksum and lone-surrogate logs name the origin file.
- `📣️blocker-report/🧪️tests`: two new summary vectors (emoji straddling the 200 cut, emoji dropped whole) and a well-formedness test; 7 pass with the Python model.

## 1054: leaked test-sandbox disk images
### Cause
- `.cache/test-sandbox/<rXXXXXX>` is the private repository root (`🧫️private-repository`). Its exit/signal hook and its stale-root sweep imported `releaseSandboxRootV1` / `sweepSandboxParentsV1` from `👤️owner`, a duplicate of the image-sweep module that only `rm -rf`s: an attached `fixed.dmg` stays attached after its file is deleted (the kernel keeps the stale path), so the sweep never sees it as a leak. The test sandbox (`📁️root`) dispose and both sandbox reclaimers had the same `rmSync`.
- The owner row only knew the test process pid, not the run, so an orphaned test process (runner killed) kept the sandbox "alive".

### Fix
- One identity module: `👤️owner` keeps the owner row and liveness; its non-detaching sweep and release are gone. `🧹️image-sweep` imports and re-exports the identity functions (no second copy).
- Run token: the owner row, the `.images.jsonl` ledger row (written at every attach by the roster) and the test sandbox `owner.json` carry `run` (`SEMIO_TEST_RUN_TOKEN`, null outside a test run). An owner is dead when the runner pid of its token is gone, even while its own pid lives (same liveness rule family as the orphan reaper); `abandonedTestSandboxV1` and the Rust twin `abandoned` take the same `runner`.
- Detach on end: `createTestSandboxV1().dispose()`, `reclaimAbandonedTestSandboxesV1`, `reclaimAgentSessionSandboxesV1`, the private repository exit hook and stale sweep now use the detaching `releaseSandboxRootV1` (root removed only when nothing stays attached; trees without an image file skip the system query).
- Harness assertion: `assertNoSandboxImagesAttachedV1(root)` (EN/DE message in the schema) runs after sandbox dispose at test end and after the private repository is retired; it fails the test file naming the images.
- Disk recovery: unchanged entry point (`leaked-images` collector, `sweepWorkspaceSandboxImagesV1`); it now judges `.cache/test-sandbox/r...` by the run-token-aware owner row.

### Tests
- `🧹️image-sweep/🧪️tests` (20 pass, real hdiutil on macOS): orphaned run (own pid alive, runner dead) is leaked and detached nested first; ledger rows carry the token; the assertion message in both languages; real release detaches then removes; real `createTestSandboxV1` dispose detaches an attached image.
- `👤️owner/🧪️tests` (token parse, runner death, bare-pid rows), sandbox suite 🧪️tests (29 pass, reclaim vectors with two new runner rows, shared with Rust: `cargo test -p semio-framework-agent-sessions` pass), private repository test pass.

## Not done / notes
- Rust `release` (agent-sessions twin) still only removes the tree; it takes the runner rule but cannot detach. TS owns image detaching.
- The coordinator's `ru9gW9u` sandbox images (owner alive) were left alone.
- `🚦️ready/🧪️tests` shows 9 failures about foreground/background deferral (stage table), unrelated to the string cuts; not touched.
