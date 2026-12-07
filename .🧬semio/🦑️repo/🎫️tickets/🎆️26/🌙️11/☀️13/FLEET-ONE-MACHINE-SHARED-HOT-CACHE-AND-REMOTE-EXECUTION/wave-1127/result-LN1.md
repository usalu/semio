# LN1 result: native launcher "exact managed workspace Source binding required"

## Root cause
- `~/.local/bin/repo` was a Go binary built on Nov 15 from a dirty tree. Its `ClassifyWorkspaceNamespace` only accepted a receipt binding whose `sourceDirectory` equals the endpoint `<root>/node_modules`.
- The 11:55 dependency sync wrote receipts with `sourceDirectory` = `.cache/b/d/m/consumer/neutral/node_modules`. The checked-in source already accepts the neutral root (`neutralRoot` / `physicalNeutralRoot`), but the installed binary was never rebuilt.
- Confirmed: a binary built from the current source runs `repo cache status` and `repo show projects` fine.

## Why it threw instead of `drifted`
The Go launcher had no `drifted` kind (only the Rust seed, `workspaces/🦀️.rs`, did). Every unprovable receipt (shape, unknown field, generation prefix, binding source/target) returned a hard `error`, and a contract-document read failure also did. The README promised the hand-over.

## Changes
- `🚀️launcher/📦️packages/🐹️go/📦️workspace-namespace/🐹️.go`: attached link with an unreadable/undecodable/unshaped receipt, a wrong generation prefix, a missing or ambiguous binding or a wrong target is now `Kind: "drifted"` (no error, no authority). A failure to read the declaration documents with an attached link is `drifted`. A link outside the declared store is still refused.
- `📦️packages/🐹️go/📦️workspaces/🐹️.go`: `PrepareWorkspacePackageLinks` leaves `drifted` untouched like `detached`, so the build implementation takes over.
- `📦️workspaces/🧬️schema/🔣️.json`: `kind` enum gains `drifted`. `ManagedCase` gains optional `outcome` (`drifted` or `refused`).
- `📦️workspaces/🧫️fixtures/🏷️managed.json`: `foreign-path` row has `outcome: refused`. Other rejected rows now mean `drifted`.
- `🧪️tests/🏷️managed-workspaces/🐹️.go`: rejected rows assert `drifted` plus a clean Prepare. New `TestWorkspaceDriftedHandsOverToTheImplementation` (future-format receipt reaches the hand-off).
- `README.md`: documents the receipt `drifted` rule and the transpiler-cache note below.

## Tests
Full launcher Go suite is green (`go test .` in `🚀️launcher/📦️packages/🐹️go`, pinned Go 1.26.9, canonical overlay). The three formerly failing tests, each with its own root cause:
- `TestRouteVectors`: fixture drift. The operations catalogue gained `test-rust`. Added to the shared fixture `⌨️cli/🧫️fixtures/🚪️entrypoint/🔣️.json` and to the schema `⌨️cli/🧬️schema/🚪️entrypoint/🔣️.json` (`buildVerbs` const). The Rust test compares its `BUILD_VERBS` with the same fixture; the TS entrypoint test passes (3 pass).
- `TestInvocationRepositoryPrefix`: code drift. The shared `repo-prefix.json` expects `--lang de --repo=a mcp` to select `a`, and the Rust entrypoint (`order_repository_prefix`) rotates the `--repo` selector to the front. The Go launcher only looked at the first argument. Ported the rule to `🧭️workspace-root/🐹️.go` (`invocationPrefixWidth`, `orderInvocationRootPrefix`, called from `invocationRootPrefix`; copies the slice, errors on a second `--repo`).
- `TestRuntimePinSelectionAndLocation`: fixture drift. `verifyInstalled` caps the executable at `download.maximumExtractedBytes`, but the shared `🧫️fixtures/📌️runtime-pin/🔣️.json` runtime had no `download` row (cap 0), so every present executable was rejected. Added a `download` row (the registry shape, cap 268435456). The code is right: the cap is a safety bound.
- Earlier change tests (`TestWorkspace*`, including the new drifted hand-over) pass.

TS (`BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`, `bun test ./<path>` from the repo root):
- `🧪️tests/🏷️managed-workspaces/🟦️.ts`: 4 pass (reads `🏷️managed.json`, with the new `outcome` field).
- `⌨️cli/🧪️tests/🚪️entrypoint/🟦️.ts`: 3 pass.
- `🧪️tests/📌️runtime-pin-contract/🟦️.ts`: 17 pass. The earlier failure was a cause I checked, not a guess: the other Bun (1.3.14) scans for test files without descending into dot-directories, and the owned runner points `TMPDIR` into `.cache/scratch`, so the test's scratch file under `tmpdir()` was never found (also with an explicit `./` path). The guard's re-run logic is fine. Fix: the test writes its throwaway `semio-pin-<pid>.test.ts` next to itself (a non-dot directory) and removes it afterwards.
- Rust tests that read the changed fixtures (`⌨️cli/🧭️repo-cli/🚪️entrypoint/🦀️.rs` `BUILD_VERBS` and `repo-prefix.json`, `🏃️script-runtime/🧪️tests/🦀️.rs` `🏷️managed.json`; no Rust test reads the runtime-pin fixture): started `repo cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-cli --lib -- repository_prefix build_verbs namespace managed entrypoint`; output in `T/🗑️generated/LN1/rust1.txt`. After 74 minutes it was still compiling the dependency closure (293 crates, no test result yet), so there is no Rust verdict. The Rust side needs no change by construction (its `BUILD_VERBS` comes from the catalogue; it already has the `--repo` rotation).

## Install
- `~/.local/bin/repo` was a plain copy (not a symlink); the build source is the `repo-mcp` Go module `💻️client/🔌️mcp` (component main), not the Rust CLI. Building the Rust CLI through `repo-mcp:install` was not needed.
- Built with the pinned Go via a canonical overlay (`T/🗑️generated/LN1/overlay.ts` writes it with `writeCanonicalGoWorkspaceOverlay`; build in the mcp module with `GOWORK=<root>/go.work -overlay=...`).
- Old binary backed up at `T/🗑️generated/LN1/repo.nov15`. Then rm, cp, `codesign -s -` onto `~/.local/bin/repo`. `~/.local/share/semio/repo/installed.json` digest updated to the new sha256 (the old digest equalled the sha256 of the Nov 15 file). Its `source` still names the vanished prototype path.
- The `~/.local/share/semio/launcher/bin/repo` Rust seed was not touched.
- Verified from the repo root: `repo cache status --lang=en` and `repo show projects` work natively.

## Extra: door failure "Cannot find module .../.l/3f08/boot-LP1/..."
- Cause: Bun's runtime transpiler cache (`~/Library/Caches/bun/@t@`) is keyed by content, not path. An entry written by an agent running from the (now deleted) `boot-LP1` overlay replays its absolute import paths. The launcher already sets `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0` (registry `launch.environment`), but the door shim ran bun without it.
- Reproduced with `repo stage test ln1probe -- <file>` (error after 0.4 s). With `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0` the error is gone.
- Fix: the shim `T/🧰️scripts/repo-door/repo` now exports the variable before exec; README notes it. Not fixed: any other direct `bun` use without the variable; the cache holds 11.8k stale entries and was left in place.
