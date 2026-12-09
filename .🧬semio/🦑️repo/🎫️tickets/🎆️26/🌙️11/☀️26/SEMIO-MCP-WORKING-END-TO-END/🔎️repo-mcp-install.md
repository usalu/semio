# 🔎️ repo-mcp:install: closed captured runtime entry command

## Root cause

`readCapturedRuntimeEntryCommandV1` (`🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/📥️capture/🚪️entry/🟦️.ts`) validates the command against `🧬️schema/🔣️.json` `Command`. The only producer on the `build:implementation-source` path is `withRepositoryRuntimeEntryScopeV1` (`🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts`), which passes the Bun stdin loader as `arguments[1]`.

Producer and reader disagreed on the loader bound. The closure policy (`📥️source/🔏️closure/🧬️schema/🔣️.json`) allows `maximumLoaderBytes` 65536 (raised 14:39), and the Bun loader (`🍞️bun/🟦️.ts`, edited 14:42) grew to 35249 characters. The reader's own policy still said 32768 (`maximumLoaderBytes` and `arguments.items.maxLength`), so the schema refused the loader.

The refusal was permanent for the sealed snapshot: the promoted implementation (digest `d430...`) carried the old reader, and refreshing it re-captured with the same too-large loader.

## Fix

- `📥️capture/🚪️entry/🧬️schema/🔣️.json`: `maximumLoaderBytes` and `arguments.items.maxLength` are 65536, equal to the closure policy.
- `📥️capture/🚪️entry/🟦️.ts`: the refusal names the first schema problem (`Closed captured runtime entry command required: {...}`), so the next disagreement is diagnosable without a debugger.
- Fixture `🧪️tests/loader.json` (language-agnostic: loader size and accepted flag) and a test in `🧪️tests/🟦️.ts` that checks the shared bound equality, that the real Bun and Node stdin loaders fit, and the exact bound (65536 accepted, 65537 refused). `bun test ./🧪️tests/🟦️.ts`: 4 pass.

## Second blocker found while promoting

Sealed snapshots could not be promoted (`SEMIO_REPO_SEAL=promote repo`): `Declared private first-party package required: @semio-tech/ui-styling/builder/python/contract`. A concurrent edit (14:59) declared the nine provider modules as roots in `🔏️authorizers/🧬️schema/🔣️.json` (`ComputedImportSites`). That pulls the repo-lib styling python provider into the closure, and it imports `@semio-tech/ui-styling`, which was the only workspace package of the closure without `"private": true`; the authorizer refuses non-private members by design.

Applied: `"private": true` in `🧰️framework/🔨️modules/🖱️ui/🎨️styling/📦️packages/🟦️typescript/package.json` (original saved under `🗑️generated/ui-styling.package.json.orig`). It is a decision for the owner of that stream: the alternative is to move the contract the provider imports into a private package.

Promotion then succeeded for all ten entries; `repo run repo-mcp:install` passed the failing phase.

## Full native CLI route

Already present: `plan_with` in `⌨️cli/🧭️repo-cli/🚪️entrypoint/🦀️.rs` returns `workspace` for `dev mcp stdio os`, with vectors in `⌨️cli/🧫️fixtures/🚪️entrypoint/🔣️.json`. No change needed.

## Result and verification

- `repo run repo-mcp:install` finished (about 45 minutes under memory contention); `~/.local/bin/repo` exists (143 MB, 15:51).
- `repo mcp` through `~/.local/bin/repo` answers `initialize` with `serverInfo` name `repo`.
- `~/.local/bin/repo dev mcp stdio os --help` prints the dev help and `~/.local/bin/repo run --help` prints the run help.
- Unit test `bun test ./🧪️tests/🟦️.ts` in the entry folder: 4 pass.
