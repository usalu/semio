# Open paths the rescue patches did not cover (2026-12-23)

Patch: `history-rescue-rest-1223.patch`. It goes last and nothing waits for it:
`history-id-guard-1223` → `split-durable-group-1223` → `history-copy-1223` → `history-rescue-1223` → `history-rescue-rest-1223` (`patch -p1 --binary`). Live only; no frozen variant.

**State: by reading. No Rust compiled or run, no TypeScript type check.** Ran: the stack applies with `patch -F0` without a failed hunk (also together with `load-failed-no-overwrite-1223.patch`); `rustfmt` parse of the changed Rust files. `transpileModule` and the TypeScript twin (17/17, Node with a `bun:test` shim) ran before the memory embargo, on TypeScript files that have not changed since. Nothing was written into live or `~/.frz`.

## Done

| Path | What the patch does | Law |
| --- | --- | --- |
| Hub document that is **open** (browser actor) | "Save Copy Without History" no longer refuses: the actor's exported archive is loaded into an instance of its own, copied and destroyed; a refused load is answered by the rescue. Progress and Cancel in the existing task row, existing EN/DE notices. TypeScript only, no wire change. | `🧼️history-free/🟦️.ts` (copy, fallback, cancel) |
| Headless / agent (MCP) | A refused saved document is `document.load-refused` → `PRECONDITION_FAILED`, with the program's reason, `wayOut: {tool: "artifact_create", argument: "withoutHistoryOf"}` and an EN/DE remedy. The argument exists: `artifact_create {artifactId: <new id>, withoutHistoryOf: <id>}` writes the copy (folder workspace) as a cancellable job; the source is only read. The tool is catalogued as `Mutation` with `artifacts.write`; `artifact_open` stays a `Query` and takes `artifactId` only. `kind` is no longer required by the schema; the handler still requires it without `withoutHistoryOf`. | `🔀️dispatch` + `🗿️artifact` quick tests, `guest-refusal-cases.json` |

Limits of the MCP copy:
- the archive travels in one command: about 6 MiB of pack and history, one guest turn, no progress inside it (same as the UI rescue);
- documents with member documents are refused (the folder write here stores a pair, not an archive);
- hub workspaces cannot write it; the remedy says so;
- no law runs the copy against a real program. Needed: a folder workspace with an over-limit pair (`🏠️workspace/🧪️tests/🔬️long`, ~80 lines);
- the refusal codes it types are `plugin.document-load.failed` and `plugin.internal.document-archive-replacement.*`, which also cover a stalled load. Whether the too-long history surfaces as one of these is **not verified**: check first when compiled.

## Not done: larger changes

Line numbers: live tree, 2026-12-23. `M` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `E` = `M/📺️renderer/🧑‍🎨engine/🧱️elements`.

### A. Hub document that does not open
In the way:
- the refusal is only an error string in the store worker: `M/🏪️store/👷️worker/🧷️actor-reservation/🧊️cold-pair-transfer/🟦️.ts:98` (`cold pair not applied`), from `installColdPair` at `M/🏪️store/👷️worker/🚀️artifact-bootstrap/🟦️.ts:310`. The shell gets no bytes to rescue from.
- what the worker holds is the **checkpoint** pair; later edits sit in the retained backbone and the socket (`🚀️artifact-bootstrap/🟦️.ts:308-310`). Rescuing the pair alone would drop them without saying so.
- there is no export to copy from either: that needs a running actor.

Needs: worker-side (or hub-side) joining of pair and later edits into one history; a new worker → shell message with it (schema, codec, Rust twin); then `openRescuedDocumentV1` in the shell; a notice that names the checkpoint. About 10 files, 500-700 lines with tests. Not verified: whether a checkpoint's history can exceed the limit at all.

### B. Native wgpu shell
The overwrite question is answered and fixed separately: see `load-failed-no-overwrite-1223.md` (opening was safe; three in-session load paths were not).

Still in the way of a **rescue** there:
- a rescue needs a second instance published as a new unkept document; the wgpu shell has no such publish step for a loaded archive.
- it performs none of the three archive verbs (`history-copy-1223.patch` hides them), so it has no copy while the document is open either.

Needs: `historyRescue` through `ReadState` into a fresh instance with progress and Cancel, publication, EN/DE notices, Rust law. About 6 files, 350-500 lines. The three verbs themselves: about 8 files, 600 lines.
