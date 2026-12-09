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
- Rust tests that read the changed fixtures (`⌨️cli/🧭️repo-cli/🚪️entrypoint/🦀️.rs` for `BUILD_VERBS` and `repo-prefix.json`; `🏃️script-runtime/🧪️tests/🦀️.rs` for `🏷️managed.json`; no Rust test reads the runtime-pin fixture): no verdict. Run 1 (`repo cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-cli --lib -- <filters>`, output `T/🗑️generated/LN1/rust1.txt`) compiled for about an hour, then the lib test target failed to compile on an unrelated test, `🏃️process/🏗️build/📜️run-record/🦀️.rs:172` ("implementation of `Fn` is not general enough": an unannotated closure). By the time I looked, a peer had already annotated the closure (`|name: &str|`, line 175). Run 2 (`rust2.txt`) ended with the tool's own "Internal error: Closed captured runtime entry command required (reference e8e90ee4)", before any test ran. Rerun it once that is resolved. The Rust side needs no change by construction (its `BUILD_VERBS` comes from the catalogue; it already has the `--repo` rotation).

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

## Follow-up: "Closed captured runtime entry command required (reference e8e90ee4)"
- Raised by `readCapturedRuntimeEntryCommandV1` (`🏃️process/🎛️owned-execution/📥️capture/🚪️entry/🟦️.ts`) when the captured command fails the schema `Command` of `🧬️schema/🔣️.json`. The message hid the schema problem.
- Cause: the closed stdin loader (the `arguments[1]` of the `bun --eval <loader> -- <digest>` entry command) grew past the declared bound 32768 units (the peer fixture `🧪️tests/loader-bound.json` records 35297). It is not a computed site missing from the closed capture.
- A peer had already changed it live while I was diagnosing: `maximumLoaderBytes` and `arguments.items.maxLength` 32768 to 65536, the error now carries the field and limit (`/program must contain at most 256 character(s)`, never the content), and a test (`🧪️tests/🟦️.ts`, `loader.json`, `loader-bound.json`) asserts the real loader fits. I did not duplicate it. That test file: 4 pass (bun test, `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`).
- After the fix reached the sealed snapshot, my filtered cargo run (`rust4.txt`) passed `build:implementation-source` and no longer raised the error. Runs 2 and 3 (`rust2.txt`, `rust3.txt`) raised it with the same tool pin before.
- Next blocker, not mine: `Rust crate semio-framework-repo-cache-store exceeds its source boundary before the compiler: 33 of 32 files, 232025 of 262144 bytes` (a peer crate over its file budget). The Rust fixture tests therefore still have no verdict.
- I killed only my own stale probe (pid 60571).

## Follow-up: `semio-framework-repo-cache-store` source boundary (33 of 32 files)
- The limit is the ordinary Cargo source boundary (992 crates declare 32; the per-crate `unitLimits` table in `⚡️caching/🔣️policy.json` is for two generated crates with 212/256 files; the effective limit is `min(policy, Cargo.toml)`). Raising it here is not justified, so I split the crate.
- Files: the crate's source closure is 33 `.rs` files. The newest, `🔒️custody/generation_writer.rs`, pushed it over. The custody layer (`🔒️custody/`: 11 `.rs` + 3 test files, built on `StoreIdentity`, `reservation`, `directory`, `mounted`) is the cohesive top layer; nothing below it references it.
- Design (staged, NOT landed; the live tree is untouched): new sibling crate `semio-framework-repo-cache-custody` in the existing member dir `🔒️custody/` (new `📦️packages/🦀️rust/Cargo.toml`, `🦀️.rs` becomes the crate root with the `request/budget/boot/...` module declarations and the same `pub use` lists), depending on `semio-framework-repo-cache-store`. The store crate keeps identity, format, reservation (now `pub mod`, `Charge`, `read`, `storage_definitions`, `mapping_resource_prefix`, `read_reservation` pub), directory and mounted, plus `pub fn observation_error` and `named_entry` (20 files left, 12 of headroom). `crate::` paths into the store became `semio_framework_repo_cache_store::`; the example `graph-store-custody-interop` and its `worker.rs` move with the custody crate. Consumers (`task-cache-status`, `library-build-graph`, `graph-generation-reader`, `repo-cli`) get the new dependency; 9 `.rs` imports (`GraphStoreBackend`, `GraphStoreRequest`, `GraphInputInventory`, `GraphGenerationFiles`, `read_settled_repository_graph`, report and compiler-peak functions, `retire_products_files`) now come from the custody crate. Registered in the root `Cargo.toml` members and `📋️build-owners.json`.
- Stage: `/private/tmp/claude-501/s/066090304875/scratchpad/cs` (32 paths; ephemeral, wiped on restart). `repo stage lock` on it ran 30 minutes and failed with a tool error, not a compile error: `Internal error: Bounded physical current reset intent required: partition le...` (cargo `build:implementation-source` step of the first workspace, `⌨️cli`). So `Cargo.lock` was not regenerated, nothing was compiled, no `check`, no precheck, no queue. 30 of the 32 staged files report an older live base (peers edited the same files since checkout), so landing needs `--rebase`.
- Not done: compile check of both crates and the four consumers, `repo verify dependencies literal-external`, the artifact name registry check, landing. The filtered cargo test remains unrun for this reason.

## Stage overlay receipt symlink (LN1b)

Cause: `landMirrorDirectoriesV1` (land overlay, `🪟️overlay/🟦️.ts`) mirrors `.cache` three levels deep and links every leaf. The leases partition capsule `.cache/b/l` therefore held `image.json` as a symlink, and the nofollow receipt observation in `♻️reset/🟦️.ts` (`readInactivePublicationDataV1`) refused it ("is link nlink 1").
Fix: new policy list `overlay.materialized` (`🏗️build/🚉️land/🔣️.json`, schema extended) naming files cloned as physical single-link files at each binding; `image.json` is the only entry. Test "the overlay mirror holds the receipt of a cache partition as a physical file..." failed first, now passes. The edits are live already, so `repo land check` on the LN1b stage reports "changes nothing"; the fix reaches commands via sealed promotion (`SEMIO_REPO_SEAL=promote`). The wider land test file had 3 timeouts under fleet load (5 s/60 s), no assertion failures.
Crate split: custody crate stays at `.../🏪️store/🔒️custody`; manifest relative paths and root/owner registrations corrected for that depth.

## Stage lock chain after the receipt fix (open)

1. Receipt symlink: fixed (overlay builds, "overlay up to date after 763 s").
2. `🌎️hub/node_modules` in the live tree was a self-referencing symlink (18:31, writer unknown) and crashed `landBindNestedDependenciesV1` with ELOOP in `statSync`; recreated it to `.cache/b/d/m/j/34f6ab9052c731b83373/node_modules` (the target the overlay held). Root cause of the self-link not found; `throwIfNoEntry:false` does not cover ELOOP.
3. Stage overlay `node_modules` held 134 workspace package links into peer CW1's overlay (`semio-wave-sp/1206/CW1/ov/n/...`), so the launcher refused: "workspace package destination names another source". Indicates the shared managed namespace is written by whichever stage binds last. Remapped in the overlay by hand; that run passed this point.
4. Now: first workspace lock (`⌨️cli` rust) fails with `Original Repo build caller required (reference 849c4019)` from `📥️caller/🪪️owned/🟦️.ts` (`sameWorkspaceCheckoutV1(capabilities, root)` or `arguments[0]!=="repo"`): the build:implementation-source script run inside the overlay is not recognised as owned by the issuing original. Not diagnosed further; each lock attempt costs about 35 min.
Crate split remains staged, unlocked, uncompiled, unlanded.
