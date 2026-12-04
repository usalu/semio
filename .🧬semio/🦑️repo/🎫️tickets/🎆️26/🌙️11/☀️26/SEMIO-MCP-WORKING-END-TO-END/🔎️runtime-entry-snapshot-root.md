# 🔎️ Runtime Entry Closure Under a Command Snapshot

## Root cause

`withRepositoryRuntimeEntryScopeV1` (`BUILD/📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts`) located the Native helper with `runtimeEntrySourcePathV1(nativeDirectoryRuntimeEntryV1())`, which resolves from `import.meta.url` of the running implementation. Once commands run from the graph snapshot (`sourceRoot`, e.g. `~/.l/3f08/s/repo-2`), that path is inside the snapshot, while every caller passes the original workspace. `relative(workspace, source)` started with `../` and was refused as "Declared repository runtime entry required".

## Design

The closure of an implementation file is a function of the checkout the implementation was loaded from, so it is captured relative to that checkout. The workspace stays the root for stores, caches and publication (callers unchanged; the provider still compares the declaration path only).

`runtimeEntryCaptureV1(workspace, source)` returns `{root, entry}`:
1. `source` inside the workspace: the workspace (unchanged behaviour).
2. Otherwise: `findWorkspaceRoot(dirname(source))` (paired `package.json` with workspaces and `📋️project.json` markers, the snapshot carries both) and the entry relative to it.
3. No such root, or entry not inside it: the same refusal.

Why not read `sourceRoot` from the caller authority: callers of this scope pass the workspace only; `callerRepositoryRootV1` accepts workspace, daemon-service and native capabilities, and only the native ones carry `sourceRoot`. The graph worker deliberately strips snapshot markers from its environment. Deriving from the loaded implementation needs no extra channel and also covers services.

`captureBuildSourceClosureV1` and `captureCompilerBuildSourceClosureV1` take any root and do not validate it against the caller authority; they read and hash files under it, so the snapshot root works.

## Other sites

`runtimeEntrySourcePathV1` is used only here; the Native storage consumers (`fixed`, `publication/owner`) only compare declaration paths. Other `relative(root, import.meta...)` sites (`🏛️sealed/🚦️trampoline`, `🚀️bootstrap` parser scope, `🧭️invocation/🔄️reload`, `⚡️executable`) are outside the failing path; they run in the sealed live entry and were not changed.

## Files

- `BUILD/📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts` (new `runtimeEntryCaptureV1`, used by the scope)
- `.../🔌️runtime/🧪️tests/📸️snapshot-root/{🔣️.json,🟦️.ts,🐍️.py}` (fixture, bun test, independent Python oracle)

Nothing in `📤️publication` or `📸️snapshot/🔄️fresh` was touched.
