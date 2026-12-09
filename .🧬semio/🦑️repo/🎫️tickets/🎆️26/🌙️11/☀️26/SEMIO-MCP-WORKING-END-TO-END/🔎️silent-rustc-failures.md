# Silent rustc failures in `repo run repo-mcp:install`

## Result
The compiler is not failing. The rustc wrapper crashes, and the crash is not silent: it is buried in the log. Search `install-try3.log` (ANSI stripped) for `LanguageTextError: unknown-key:cargo.the-broker-closed-the-connection-before-it`. The Bun stack trace comes from `repoErrorV1` called by `dropped` in `unit-cache/🛰️broker/🟦️.ts:27`. Cargo then prints only `could not compile ... process didn't exit successfully: rustc-wrapper-6c2ed5a55011cc8a`.

## The reference ID
`(reference xxxxxxxx)` is `faultReferenceV1`, the first 8 hex digits of sha256(name + message). The record is `.cache/f/faults/<reference>.log`, written by `recordFaultV1`. The records for 02e085f5, fcd94e9c and 9f9ab4e7 hold only the generic message `Cargo artifact build failed: ... could not compile <crate>`. They have no rustc stderr. The real diagnostic is in the relayed Cargo stderr of the log.

## Root cause
1. A stale, inconsistent tooling snapshot runs the wrapper. `rustc-wrapper-<digest>` is named after the sealed module snapshot `.cache/b/r/m/u/sealed/6c2ed5a55011cc8a`, created 03:07:06. Its TS `broker/🟦️.ts` calls `refuseCachingV1("failed","cargo.the-broker-closed-the-connection-before-it")`. Its `caching/📖️texts/🔣️.json` is the old 234-line catalog without that key. The live catalog has 2974 lines and has the key. The snapshot caught a concurrent edit that migrated `new Error(...)` to the catalog: the TS had landed and the JSON had not. The seal validates syntax and boots only the script entry. It does not check catalog keys.
2. The install session keeps getting that digest. Leases and the pointer file `pointer-89c293e2539029ab.json` show the install tries at 03:41-03:43 and the later ones leasing `6c2ed...`. Other processes (repo MCP) lease the consistent `98e077e4923e578c`, which is byte-identical to the live tree. The install runs from an older pinned implementation closure (`.🧬semio/🦑️repo/⚡️cache/implementation/...`), whose sealed view reproduces `6c2ed`. This last link is inferred from the lease pattern; I did not trace the reader that pins it.
3. The trigger is a broker connection drop. A unit-cache broker socket closes before it answers, probably from memory pressure or a slow broker. In a consistent tree this raises a handled `lost` error and the unit goes on. In the stale snapshot, building that error throws `LanguageTextError` inside a socket callback, which is uncaught, so Bun aborts. A different crate hits the drop on each try, about 10-13 s into Cargo. That is why the failing crate changes while each crate compiles fine alone.

## Not the cause
- Signal kills: no `ended by SIGKILL` line, and `unitKills` is empty.
- Ingress refusal: no "Original compiler ingress" text.
- The relay does not drop stderr; the trace is there.
- The Capacity growth worker exit 2 is separate and not fatal.

## Files changed
None. The defect is a stale snapshot, not a code path. Adding catalog-key validation to the seal would be a larger change in a file other agents are editing.

## Retry
A retry that runs from the same pinned closure will fail again as soon as any broker drop occurs, which is likely under this memory pressure. A retry is expected to pass only after the install starts from a closure sealed from the current tree (digest `98e077...`, same as the live bytes). Options: start the install from a fresh `repo` launch so the closure is rebuilt, or retire `.cache/b/r/m/u/sealed/6c2ed5a55011cc8a` and `pointer-89c293e2539029ab.json` (leased by live processes, so first stop those). Reducing memory pressure also lowers the broker drop rate.
