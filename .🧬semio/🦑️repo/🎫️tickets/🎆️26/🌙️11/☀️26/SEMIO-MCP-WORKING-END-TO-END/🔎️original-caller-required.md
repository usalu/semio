# "Original Repo build caller required (reference 849c4019)" in generate and typegen tasks

## Verdict
No source fix is needed in the TypeScript kernel. The refusal is deliberate and the only open item is that the installed native `repo` binary predates the native Cargo launch that replaces the refusing path. The "sources moved" note is unrelated noise.

## Reference and fault record
- `849c4019` is `sha256("Error\nOriginal Repo build caller required")[:8]` (`faultReferenceV1`), so the fault was a plain `Error` with exactly that text. Its store file would be `<cwd>/.cache/f/faults/849c4019.log` (schema `FaultStore`, override `SEMIO_FAULT_DIRECTORY`); none exists on this machine and the nested process runs in a project cwd, so the stack is not recoverable from disk. The stack is not needed: the throw is known.
- The bare throw was `readOwnedBuildInvocationV1` in `🏗️build/📥️caller/🪪️owned/🟦️.ts` (HEAD): one `Error("Original Repo build caller required")` for three different conditions. An uncommitted peer edit (14:27 today) replaced it with keyed refusals (`ownedCallerRefusalV1`, law `📥️caller/🧪️tests/🚫️owned-refusal`). The failing runs used a sealed snapshot older than that edit, hence the bare text.

## Actual condition (reproduced once with the current seal 4dbc17225b19)
`repo run @semio-tech/framework-actor-rs:typegen:prototype` now prints: `Original Repo build caller required: the issued caller was started as "nx", not as "repo" (a task of another build tool cannot start Repo build commands without declaring them)` (`caller.first-argument-refused`). Same for `ui-contract-rs:generate`.

## Why
1. Every Nx task carries the native Nx caller envelope (`arguments[0]==="nx"`, `projectOwnedNxProcessEnvelopeV1`).
2. The task script (`🎭️actor/🧬️typegen/🏃️execution`, `runAdmittedCargoCommandV1` -> `runRepositoryCargoCommandV1` -> `runNativeCargoWordsV1`) spawns `repo cargo ...` inheriting that envelope.
3. The installed native CLI `~/.local/bin/repo` (Dec 6 15:51; identical to `.🧬semio/🦑️repo/⚡️cache/🗃️bin/prototype/repo/repo`) only validates the Cargo request (`cargo.ingress.checked`) and then falls through to the TypeScript kernel `⌨️command/🦀️cargo/🟦️.ts`, whose first statement `readOwnedBuildInvocationV1` admits only Repo build callers and refuses the Nx caller. Its strings contain neither `cargo.native.finished` nor "Repository Cargo cannot start natively".
4. The native Rust run of `repo cargo` (`⌨️command/🦀️cargo/🦀️.rs`, uncommitted peer work from 14:27 today: capacity grant, store selection, child custody, exit status; no caller envelope read) is the path that makes nested Cargo calls from Nx tasks valid. It is in the tree but not in the installed binary, and promoting the TypeScript seal does not rebuild the Rust binary.

## Ruled out
- Nested task losing the caller environment: the envelope arrives intact (the refusal names its first argument `nx`).
- Wrong `repo` on PATH (seed launcher, earlier tickets): `which -a repo` here resolves `~/.local/bin/repo` first; the failing text is the same either way.
- Widening `readOwnedBuildInvocationV1` to Nx callers: contradicts the schema-first caller contract and law row `nx-task-caller`.

## Action
After the promote, rebuild and install the native `repo` CLI from the tree that contains `⌨️command/🦀️cargo/🦀️.rs`, then rerun `repo run semio-hub-note-component:component:prototype`. Until then the two tasks keep failing, now with the keyed message. No test was added: the existing fixture law `owned-refusal` already pins the Nx row and its en/de text.
