# 🧷️ Five repairs on top of the packages

State 2026-12-23. Each patch applies alone, in any order, after `law.patch`: `git apply <patch>` from the root. **The four Rust patches are not compiled or run yet** (the build slot was taken); the TypeScript of the fifth has run. Checked: the patches fit, all Rust files parse, the law still finds exactly its 61 exceptions, no crate exceeds a size limit. No dependency changes, `Cargo.lock` stays.

| Patch | What changes |
|---|---|
| `mcp-whole-list.patch` | One listing page holds 256 rows instead of 64 (`maxPageItems` in the MCP schema), so clients that ignore `nextCursor` see all tools. No client limit against it was found in the repo; clients themselves were not tested. The limit also holds for `tasks/list`. An answer above 1 MiB is still refused; the new test covers the real tool list of every profile. A second test compares all default limits with the schema. |
| `image-shards.patch` | Holds two changes, 13 files; `ports/shard-budget` is in here and must not be applied as well. (1) From shard-budget: the unused "budget right now" functions go in Rust and TypeScript, the tests follow the rule the code has (a shard is refused below its working set plus headroom). (2) A missing cache folder is named ("… cannot be created because the cache root above it does not exist …") instead of "another process is changing the image shards". The cleanup no longer waits ten seconds for a folder that is not there. |
| `test-program-name.patch` | A test program is recognised by its name, which Cargo ends in 16 hexadecimal digits, not by the folder `deps`. The rule stood twice: for the capacity ledger and for the journal of stopped processes. Both use one function in `process-identity` now, with shared cases. Until this patch is in, tests built in the new layout write to the real records. |
| `tls-unproven-end.patch` | See below. |
| `typescript-leftovers.patch` | 23 files, see below. |

## `typescript-leftovers.patch`

Before and after for every red test file: `typescript-run.md`. What the installed `repo` says in both languages: `first-look.md`.

Product:
- `🔩️native/🥾️bootstrap/🐚️.sh`: `rustup_manifest_unpinned` had lost its backslashes (turn 12, made by `ports/developer-tools/rest-of-gate.py`, which must not be run again as it is). The pinned Rust toolchain always counted as unverified, so setup asked for a person. New tests cover it and the refusals for switched-off downloads.
- The catalogue no longer lists tool names as a closed set for `tools setup`; the command itself still refuses an unknown one. Both generated files (`⚙️operations/🗜️runtime`, `📖️help/🗜️runtime`) are written anew; the help one was already out of date. The installed `repo` shows this after its next build.
- `🔢️event-encoding/🦀️.rs`: two raw control characters in a docstring, no code.

Tests: 14 test files and two example files follow the new wording and structure. Two left-over copies named `🟦️-orig06.ts` are deleted; each holds no test its `🟦️.ts` lacks by name. 19 more files with that ending remain.

## The end of a TLS connection on macOS

`tls-end-probe.c` and `tls-end-probe.py` (local connections only) show: Network.framework reports a server that says goodbye and a server that is cut off in exactly the same way, with TLS 1.2 and 1.3. Only a hard reset is an error. OpenSSL and SChannel do tell the two apart.

So the macOS part reports every such end as "cannot tell whether the server had finished". Answers with a length or in chunks are complete before that and are not affected. Answers with neither are now refused over `https` on macOS **even when the server ended properly**; no server in the tests answers that way. Answers 204 and 304 have no body and no longer wait for the end.

## To run once the slot is free

One call, tests of eleven crates: `semio-framework-process-identity`, `semio-framework-process-owned-child`, `semio-framework-capacity-ledger`, `semio-framework-repo-cargo-image-shards`, `semio-framework-repo-cargo-gc-once`, `semio-framework-repo-fleet-tls`, `semio-framework-repo-fleet-http`, `semio-framework-repo-fleet-status-reader-context`, `semio-framework-repo-fleet-status-reader-fleet`, `semio-framework-repo-mcp`, `semio-framework-repo-cli-mcp-verb`.

The gate cannot be built on this Mac (see `../gate.md`).
