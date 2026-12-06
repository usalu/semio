# semio-os-mcp does not launch (exit 137) - 2026-12-05

## Symptom
- The `semio` server of `.mcp.json` (`repo dev mcp stdio os ...`) answers `initialize` as the warming gateway (`serverInfo.version` is `warming`), then never lists tools: the gateway logs `[semio-os-mcp] unavailable: the server exited with null` (killed by a signal).

## Root cause
- Published executable: `.cache/b/r/m/published/6d3390d7b4aeb20c3436/prototype/semio-os-mcp` (615,627,728 bytes, written Nov 30 03:32).
- Its `LC_CODE_SIGNATURE` blob (offset 610,855,280, 4,772,448 bytes, the last bytes of the file) is zero-filled for its first 3.6 MB: the SuperBlob magic `0xfade0cc0` is missing, `codesign -v` says "invalid or unsupported format for signature".
- The kernel refuses to exec it: `log show`: `proc N: load code signature error 4 for file "semio-os-mcp"` followed by `AppleSystemPolicy: Security policy would not allow process`, then SIGKILL (137). It is neither the warden nor a resource limit (the warden's service patterns already exempt `semio-os-mcp stdio`).
- Why it stayed broken: nothing between cargo and the launch ever looked at the executable's bytes beyond a digest. The capture accepted it, the publication was identical to every later capture, the freshness check (`mcpBinaryFreshness`) only compares source mtimes with the sources record, and the reader (`withRepositoryPublishedCargoExecutableV1`) only checked existence, mode, size and its own digest. The gateway therefore exec'd a dead binary on every Claude Code start.
- How the zeroed region came to exist (Nov 30 03:32, 4 GB sparse compiler image `prototype`) could not be reconstructed from the surviving evidence; the guard below makes any such loss fail at the earliest point.

## Fix
- New `machOSignatureDefectV1` (`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🔏️signature/🟦️.ts`): reads Mach-O (thin and fat) headers and the first 8 bytes of each signature blob; reports a missing/zeroed/oversized blob or an unsigned arm64 image; no-op for non-Mach-O files; cross-platform, no external tool.
- Capture (`📦️artifacts/🏗️native-build/🟦️.ts`, `withCompletedCargoArtifactCaptureV1`): refuses a cargo output with a defect, so a broken executable is never published.
- Reader (`🛍️products/🦑️repo/.../📥️published/🟦️.ts`): a published executable with a defect throws `PublishedArtifactAbsentV1`, the existing "absent, rebuild it" signal, so the dev gateway logs it, stages and republishes instead of exec'ing a dead binary.
- Tests: `🔏️signature/🧪️tests/🟦️.ts` plus fixture `🔣️.json` (synthetic Mach-O cases, and on macOS a cross-check against Apple's `codesign --verify` on a zeroed copy of a real binary), suite `native-executable-signature` (`🧪️testing/🗂️suites/🔣️.json`, target `test-native-executable-signature` in the process `📋️project.json`); the published-reader suite gained `published-unrunnable-law`.

## Probe
- `semio-os-mcp-launch-probe.py` (this folder, run from the repo root): spawns the exact `.mcp.json` command, sends `initialize` and polls `tools/list`, exit 0 only when tools were listed.

## Verification (2026-12-05 08:40)
- `bun test` of the new suite file with the repo's own bun: 2 pass (synthetic cases; macOS: `codesign --verify` and our verdict agree on a re-signed thin copy of `/usr/bin/true`, intact and with a zeroed signature). `repo run @semio-tech/framework-process:test-native-executable-signature` queued behind host capacity for over 9 minutes and was cancelled by its own timeout, so it still has to be run once the host has room.
- The check reports the published binary as `code signature blob is not a signature (magic 0x0, a lost or zeroed region)`.
- Probe with the fix in place: `initialize` answers in 1.2 s, the gateway no longer dies (no exit 137), it waits for staging (queued for capacity) and `tools/list` stays empty until the executable is republished.
- Not verified: tools listed. The rebuild (`repo run @semio-tech/framework-os-mcp-rs:build`, log `🗑️generated/semio-os-mcp-launch/build2.log`) was still reading the project graph at 08:40 behind other agents (6 GB graph plan, memory guard in danger). When it finishes, rerun `python3 semio-os-mcp-launch-probe.py 300` from the repo root; if the freshly linked cargo output carries the same defect, the capture guard fails the build with the defect text (that would point at the linker or the compiler image, not at publication).

## Crash- and ENOSPC-safe publication (coordinator request, 08:50)
- Publication was already atomic at directory level (`📤️publication/📥️sources/📦️capture`: files are written into a fresh `.stage-*` directory beside the destination, which is renamed into place only after a full recheck), and every write result was checked for short writes. What was missing: no fsync, no read-back of what landed on disk, no Mach-O check of the written copy.
- `durableArtifactDefectV1` (`🏗️native-build/🔏️signature/🟦️.ts`): fsync, exact-extent check, read-back digest against the source digest, then the Mach-O signature check, all on the written descriptor. The capture calls it before a file counts as written; a defect throws "Artifact capture wrote an unsound file", the stage is removed and the previous publication is never renamed over.
- Stage cache restore (`🗃️stage-cache/🟦️.ts`) now also checks the restored copy's Mach-O signature (it already verified size and digest).
- Tests: `🔏️signature/🧪️tests` (read-back of a short and of a hole-ridden write; 3 pass); `testUnsoundWriteKeepsPublicationV1` in `📤️publication/🧪️tests/🟦️.ts` (portable synthetic arm64 image with a zeroed signature must be refused, the previous published file stays byte-identical, no `.stage-*` remains). The publication suite itself is queued behind host capacity (`🗑️generated/semio-os-mcp-launch/pub-test.log`) and has not run yet.

## Republish attempt after the reboot (2026-12-05 19:00-19:20): BLOCKED, not republished
- Host idle check passed (no `dependencies sync`; rustc only from other agents, so no cargo of mine ever started). Logs: `🗑️generated/mcp-build*.log`.
- `repo run @semio-tech/framework-os-mcp-rs:build` fails before the graph is read: `stat .cache/b/d/m/j: no such file` (the Go launcher still resolves the workspace mounts `.cache/b/<l>/m`, which no longer exist; the state moved to `~/Library/Caches/semio/state/3f08bbea`, known gap in `cache-image-tcc-exec-hang-2026-12-05.md`). Exporting `SEMIO_MACHINE_STATE_DIRECTORY=~/Library/Caches/semio/state/3f08bbea` gets past it.
- Next failure (deterministic, build4.log): `Original optional gate identity required`. `state/b/g/m/optional-gate.sqlite` still records root `/Users/ueli/Documents/semio/.cache/b/g/m`, but the image root is now the state path, so `openBuildGraphOptionalLedgerV1` (`📥️inputs/💾️storage/📒️ledger/🟨️.mjs`) refuses. The relocation must re-own the optional gate/ledger (or treat a root-mismatched optional cache as disposable and recreate it); the same may hold for other `.sqlite` ledgers.
- Not done on purpose: no hand edit of state databases and no weakening of the identity check while the relocation agent is working on the same area. The probe was not rerun; `tools/list` is still unanswered.
