# Debug print guard

Why: temporary diagnostics (`eprintln!("[DEBUG] ...")`, `[CLOSEDIAG]`, `[TRACE-SEL]`, `dbg!`) were merged into product code and shared test support. They shipped into a hub wasm and failed every browser scenario, and they allocated inside observed retirement regions and failed the framework job laws.

## Where it lives (extends the existing source check, no new tool)

`repo limits` is the source check agents and humans already run, and `repo land` already had a `debug-lines` gate that only knew the marker `[DEBUG] `. Both now use one scanner.

| Piece | Path (under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/`) |
| --- | --- |
| Scanner | `🚧️limits/🐞️probes/🟦️.ts` (reuses the Rust tokenizer of `🚧️limits/🧾️rust-source`) |
| Policy (rules, markers, audited allow list) | `🚧️limits/🔣️.json`, section `probes` |
| Messages en/de | `🚧️limits/📖️texts/🔣️.json`: `debug.marker`, `debug.macro`, `debug.statement` |
| Finding kind `debug` in the report schema | `🚧️limits/🧬️schema/🔣️.json` |
| `repo limits [--all \| <path>...]` | finding rows kind `debug`, always `over` (exit 1); `--all` now also covers `🌎️hub` |
| `repo land` gate `debug-lines` | `🚉️land/🔬️gates/🟦️.ts` `landDebugLinesV1` (the land policy keys `debugMarker` and `debugAllowPaths` are gone, the limits policy owns the rules) |

## Rules

1. Marker strings are forbidden in every Rust and script file (any line, comments and strings included): `[DEBUG]`, `CLOSEDIAG`, `TEMPDIAG`, `VPHASE`, `TRACE-` (a letter marker needs a non-identifier character before it). No exception except the guard's own folder, the nx graph file that parses an external producer log, and `🎓️teaching/` (progress scripts that use the tag on purpose).
2. Rust `dbg!` is forbidden everywhere, also in binaries and tests.
3. Rust `eprintln!`, `println!`, `eprint!`, `print!` are forbidden in library code. Allowed: binary targets (`bin`, `examples`, `📚️examples`, `benches`, `⌨️cli` folders, `build.rs`, files with `fn main`, crates whose manifest has `[[bin]]` or `role = "tool"`), leaf test files (`🧪️tests`, support folders excepted), items behind `#[cfg(test)]` / `#[test]`, a print within 3 lines after `runtime_diagnostics_enabled` (the typed gate of `semio-framework-trace`), and the audited `allowPaths` list.
4. Script files: `debugger` statements. Plain `console.*` stays allowed, only the markers are refused (938 files use `console.log` legitimately).
5. Allowed alternative named in the message: Rust `semio-framework-trace` (`🧰️framework/🔨️modules/⏱️trace`) or `semio-framework-diagnostic`, scripts the typed notice port of the command.

Message (en): `OVER <file>:<line>: <item>! in library code writes to a stream the host owns ...; Fix: delete it, or report through semio-framework-trace ...`. German equivalent with `Behebung:`.

`allowPaths` holds 30 audited whole files (CLI tools such as `🧬️semio` and the graphql fs-context sync, the plugin host log forwarders, process-level error reporters, hub server `[WARN]` lines, env-gated direct-child probes). Every entry is a debt to migrate to the trace channel, none may be added for a probe.

## Tests (language-agnostic table plus independent oracle)

`🚧️limits/🧪️tests/🐞️probes/`: `🧫️fixtures/🔣️.json` (24 cases with expected `[line, rule, item]`, manifests included), `🐍️oracle.py` (separate Python implementation: own comment and literal stripper, regexes, own cfg(test) span finder), `🟦️.ts`.
Checks: fixture table, Python equals the table and equals TypeScript, `grep -F` oracle for marker lines, TypeScript equals Python on 300 real checkout sources, and the end to end `limitsCheckV1` / `limitsFormatV1` message in both languages. The existing limits and land tests were adapted (`debug` kind, new land gate text).

## Sweep of the current tree

`🧰️framework`, `✏️s`, `🌎️hub` (73,576 source files, 29 s): 473 findings at first, 0 now.

Removed (probes): `[CLOSEDIAG]` counters (value retirement controlled, lifecycle-stores, cleanup-pumps `mark`, mounted-owner), all `[TRACE-SEL]` / `[TRACE-RECEIPT]` lines in the reactor and cancellation issuer, `[PROBE ...]` prints (set-field, typed-operation-unit, jobs, native replay), ungated `[TRACE]` prints (ui seal, cold diff, scene retirement, lifetime close, `openSpace`), `[work-frame-sizes]`.
Renamed (text only, behaviour kept): `[DEBUG]` prefixes in `dbg_post_take`, `debug_claims`, fem/brep/gen3d/drawing test prints, replica crash tests, a doc comment; the drawing browser harness no longer collects the tag; absence assertions use a split literal.

Not verified: no cargo build was run (the edits were checked with `rustfmt --check` for syntax only, 104 files); the removed probes may leave unused-variable warnings that a build shows. A peer's in-flight probe in the same files is removed too.
