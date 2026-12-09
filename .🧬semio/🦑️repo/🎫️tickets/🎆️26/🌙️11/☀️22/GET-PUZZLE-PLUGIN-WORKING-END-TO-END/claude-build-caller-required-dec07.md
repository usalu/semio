# "Original Repo build caller required (reference 849c4019)" in generate:prototype and typegen:prototype

## Where the text comes from
- Reference 849c4019 is the internal-error id of the refusal thrown by `readOwnedBuildInvocationV1` / `ownedCallerRefusalV1` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🪪️owned/🟦️.ts`. Texts: `🏗️build/📖️texts/🔣️.json` keys `caller.{first-argument,schema,checkout}-refused`. The sealed snapshot still has the old unkeyed `Error("Original Repo build caller required")`.
- Reader: the TS kernel of `repo cargo` (`🏗️build/⌨️command/🦀️cargo/🟦️.ts`, first statement of the kernel).

## Why the caller is missing
- The cargo step is `runRepositoryCargoCommandV1` (`🏃️process/🦀️cargo/🎟️admission/🟦️.ts`), which runs `repo cargo --store=... --configuration=... -- <args>` via `runNativeCargoWordsV1` (`SEMIO_REPO_BINARY` or `repo`), from the `repo ./📜️script.ts ...` task of an Nx `repo:script` executor.
- The child inherits the Nx task envelope: `arguments[0]==="nx"`, no `tool`. Admission requires a Repo build caller (`arguments[0]==="repo"`, schema with `tool`, same checkout). It fails the first-argument and schema conditions, not the roots. Deliberately not widened: law `📥️caller/🧪️tests/🚫️owned-refusal` row `nx-task-caller` pins the refusal.
- Real cause: the working tree already makes `repo cargo` a native Rust verb (`🏗️build/⌨️command/🦀️cargo/🦀️.rs`, plus `🛤️session`, `🎚️test`) that never reads a Repo caller envelope and never reaches the TS kernel. The installed `repo` (`~/.local/bin/repo` -> Go launcher, 456 KB, 18:43) has no native cargo verb (no `captureUnsupported`), so it forwards `cargo` to the old TS kernel. Same diagnosis as the peer note `☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/📓️build-caller-refusal.md`.

## Fix
- Source already contains it (native verb + localized refusal by a peer). I changed no source: widening the TS kernel to Nx callers would contradict the schema-first caller contract and the native verb replaces the kernel.
- Needs: build and install the Rust CLI from the current tree (`repo run repo-mcp:build --configuration=prototype`, then `repo run repo-mcp:install`); the peer note records that this was blocked by crate source-boundary admissions (readers crate split done; `semio-framework-repo-graph-producer` still over 256 KiB). It also needs a promotion of the sealed implementation so `repo test-file` snapshots carry the keyed refusal and kernel. Not performed (promotion forbidden to me).
- So `repo test-file` for the registry descriptor-verification test will keep failing until the launcher/CLI install; promotion alone does not fix it, the installed binary does.

## Tests
- `bun test` of `📥️caller/🧪️tests/🚫️owned-refusal/🟦️.ts` (under `repo capacity run --memory=1500`): 1 pass, 0 fail, 34 expects. The registry test was not rerun.

## Changed files
None by me (this note only).
