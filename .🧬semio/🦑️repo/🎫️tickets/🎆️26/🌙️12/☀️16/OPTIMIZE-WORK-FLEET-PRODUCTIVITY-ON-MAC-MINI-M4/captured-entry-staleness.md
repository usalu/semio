# Captured runtime entry staleness: investigation

Result: hypothesis NOT confirmed. No stale-closure store exists; no code changed.

## Where the provider gets the closure
- `withRepositoryRuntimeEntryScopeV1` (`library/build/source/closure/command/runtime/🟦️.ts`) builds ONE command per invocation scope: capture (`captureBuildSourceClosureV1` for role admitted, `captureCompilerBuildSourceClosureV1` for compiler/report), then `buildSourceClosureTextV1`, implementation = sha256 of the closure text. The provider is a closure over that local `command` (`live` flag, dies with the scope). Nothing is persisted or keyed by entry path/tool generation.
- admitted role: walks the admission baked into the running implementation (`import.meta.semioCapturedPhysicalSources`), re-checks each file against disk by sha256; a mismatch ends in `closure.source-differs`, and `withMovedClosureReadmittedV1` then re-admits from disk (process-local map keyed by workspace+entry+scope, dropped on any mismatch).
- compiler role: captures from disk, no memo (the source memo file is used only when an environment is passed, and replay verifies every file sha256 plus the implementation digest).
- The loader file in `$TMPDIR/semio-captured-loaders-<uid>/<sha>.loader.js` is content-addressed and verified on write; it carries no closure.

## Evidence
- Digest `5942e716...` appears only in runs 20261217T005143 and T010524 and the older faults (4e94aaf4, c9ddd03f, 02:03): all BEFORE the fix landed (directory `🟦️.ts` mtime 02:28). The sync4 run (T031252) log contains no `allocate` child command line at all.
- Fresh capture of entry `.../📁️directory/📜️script.ts` from the current tree: 81 files, directory `🟦️.ts` sha d00c690e..., contains `foldSafeRefusals`, no `port.kind==="journaled"&&(protocol.foldSafeRefusals` guard; closure digests 3db2b736... and cb85ae55... (two captures minutes apart differ, the tree is replicated live). Never 5942e716.
- The sealed snapshot ac07e8b4ac05 (store `implementation/35950a5cfda11c79`) holds the new directory `🟦️.ts` and the schema with `caseInsensitive` in `foldSafeRefusals`.
- Fault 21d6df69 was written 04:21:41 (the self-reinstall run, not the 04:12 sync) and its stack has no `captureOwnedCommandV1` child frame, unlike c9ddd03f: the error is thrown in the parent process via `enforcement/compiler` -> `budget/opening`.
- The installed binary `~/.local/share/semio/repo/g/588bd424.../repo` (built Dec 16 19:06) embeds an OLD directory schema: `foldSafeRefusals` = caseFeature, caseBuild, caseAccess (no caseInsensitive). Compiled TS is bytecode and is not greppable.

## Leads (unresolved)
1. The failing code path runs from the installed binary's embedded old schema/code, not from a cached closure: a bootstrap cycle, since the reinstall that would replace it runs through the same old binary (reinstall.log ends with the same fault).
2. To prove which closure the child gets, log `publication.sha256` in `withRepositoryRuntimeEntryScopeV1` (profile phase `nx.runtime-entry.command`) on the next run and compare to a fresh capture.
