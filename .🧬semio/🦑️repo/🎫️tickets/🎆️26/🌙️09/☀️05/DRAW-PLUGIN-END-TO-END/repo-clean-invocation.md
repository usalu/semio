# repo clean: missing Script invocation envelope

## Cause
Native `repo clean` (`📚️library/🧼️workspace-cleanup/🔌️tools/🦀️.rs`, `run_script`) spawns `repo <script.ts> dependency-preservations` by path. No envelope is inherited (native `clean` issues none), but `🧼️workspace-cleanup/📜️script.ts` called `receiveScriptProcessInvocation` directly, which requires `SEMIO_SCRIPT_PROCESS_INVOCATION` and throws "Original parent Script process invocation required". `receiveOrOpenScriptProcessInvocationV1` alone is not enough: it opens a root with empty capabilities, and the dependency storage then refuses ("Original native caller capabilities required").

## Fix (TS only)
`📜️script.ts` now ends with `runRepoScriptMain(router, import.meta.url)`, the pattern of the other path-launched scripts. It receives the parent envelope when present, else opens a root with `workspaceCallerV1` capabilities. No Rust change, no native rebuild.

## Verification
- `repo <script.ts> dependency-preservations` runs and prints `[clean] dependency-preservations retired=0 retained=0 entries=0`.
- `repo clean --language=en` verified end to end (see chat report).
