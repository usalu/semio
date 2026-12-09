# Nested `repo cargo` refused: "Original Repo build caller required (reference 849c4019)"

## Root cause
The seed launcher first on PATH (`/private/tmp/claude-501/s/292526991623/scratchpad/bin/repo`, repo launcher 1.1.0 "seed") is not the native Repo CLI:
- `strings` shows no native cargo verb (`captureUnsupported`/`take_capture`: 0) and no `SEMIO_REPO_BINARY` (0). The native CLI (`~/.local/bin/repo`, 215 MB, 16:07, and `.🧬semio/🦑️repo/⚡️cache/🗃️bin/prototype/repo/repo`) has both (4 and 4).
- `runNativeCargoWordsV1` (`🔨️modules/🏃️process/🧪️testing/🦀️cargo/🛤️native/🟦️.ts`) spawns `env.SEMIO_REPO_BINARY ?? "repo"`. The native CLI exports `SEMIO_REPO_BINARY` to its children (`configure_build_executable` in `⌨️cli/🧭️repo-cli/🏃️script-runtime/🦀️.rs`); the seed does not, so `repo` is resolved through PATH, i.e. the seed again.
- The seed forwards `cargo` to the old TS kernel (`🏗️build/⌨️command/🦀️cargo/🟦️.ts`), whose first statement `readOwnedBuildInvocationV1` admits only Repo build callers (`arguments[0]==="repo"`, caller schema with `tool`, same checkout). The inherited issued envelope is the Nx task caller (`arguments[0]==="nx"`, no `tool`), so it refuses with `caller.first-argument-refused`. The sealed implementation snapshot still carried the old unkeyed `Error("Original Repo build caller required")`, hence the bare text. Roots are fine.
- The native Rust `repo cargo` never reads a Repo caller envelope, so nested calls from Nx tasks work with it. Same diagnosis as `☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/📓️build-caller-refusal.md` and `☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END/claude-build-caller-required-dec07.md`.

The refusal is deliberate and pinned by law `📥️caller/🧪️tests/🚫️owned-refusal` (row `nx-task-caller`); widening the TS kernel to Nx callers would contradict the schema-first caller contract. No source change.

## Fix
Run with the native CLI first on PATH (the stale 1.0.0 launcher noted earlier has since been replaced: `~/.local/bin/repo` is now the 1.1.0 native CLI with the cargo verb; `repo cargo --help` and `repo run --help` work). Do not put the scratchpad seed on PATH, and do not rely on the bootstrap setup to install it.

Optional hard pin: `export SEMIO_REPO_BINARY=$HOME/.local/bin/repo`.

## Rerun
```
cd /Users/ueli/Documents/semio
PATH=$HOME/.local/bin:$PATH repo run @semio-tech/framework-actor-rs:typegen --lang=en
PATH=$HOME/.local/bin:$PATH repo run @semio-tech/draw-js:test --lang=en
PATH=$HOME/.local/bin:$PATH repo run --source=live @semio-tech/framework-os-dev:activate-draw-react-prototype --lang=en
```

## Evidence / status
- Binary inspection as above; no test was needed since no source changed.
- A confirming repro was started in the background with the native CLI first on PATH (`pid` via `ps`), log: `🗑️generated/typegen-repro.log`. At report time it was still capturing the source snapshot; its outcome is not established here. Check for `framework-actor typegen export started` followed by cargo progress rather than `849c4019`.
- Delete `🗑️generated/` when the ticket closes.
