# Result H388 (TEMPDIAG/TRACE/raw print gate, wave 8, 11/30) - rev 1

not ready: stage written and parse-checked, `repo land check` NOT run yet (cas volume at 138 MiB free, load 48; the brief requires >= 13 GiB free and load below 22). Gate test cases written, not run.

not ready (the gate tests never ran; the stage is staged for the proof window): /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H388/stage (stage.json `after`: stage-H341-debug-prints; see the H341 note below)

## Stage contents
- Gate (land/🔬️gates/🟦️.ts): `landDebugLinesV1` now reports the lines a changeset ADDS under the debug roots (a line the live counterpart already holds is not new; without a live root every line counts). Two kinds: `marker` (`[DEBUG`, `[TRACE`, the TEMPDIAG tag) and `print` (raw print statements: Rust print/println/eprint/eprintln/dbg macros, console log/error/warn/info/debug, process stdout/stderr write, Python print(, Go fmt.Print*) in code extensions. New exported helper `landDebugScopedV1` (debug root, not allow-listed path, not a test-only or declared output segment). Text keys `debug.row` and `debug.print.row` (en/de).
- Policy (land/🔣️.json, gates): `debugMarker` replaced by `debugRoots` (framework, .storybook, ✏️s, teaching, hub: H341's widening), `debugMarkers`, `debugPrintPatterns`, `printExtensions`, `debugAllowPaths` (empty), `debugAllowSegments` (`/🧪️tests/` test-only, `/⌨️cli/` declared output boundary). The marker tag TEMPDIAG is written as an escape in the policy so the policy does not refuse itself; the gate source writes no marker literal.
- Schema (land/🧬️schema/🔣️.json): the new keys, required list updated.
- Tests (land/🧪️tests/🟦️.ts): new table test "the debug-line gate refuses ..." (12 table cases plus the no-live-root case: marker, print in .ts/.rs/.py/.go, unchanged live line passes, .md out of scope, test segment, cli segment, outside roots, escaped marker, marker precedence) and `mini()` sets `debugRoots:["lib"]`. The existing red debug-line gate test still applies.
- Probe removal: 39 standalone TRACE probe lines removed in 28 product files; the mesh-render probe (asserted by a World3dHost component test) was taken back out of the stage (rg `[TRACE` filtered to print statements; comments and string-logic excluded). Each removed line is a complete single-line statement (or a one-line body statement), preceded by a statement line, not in a catch, else or arrow body. Lists: scratchpad H388/deleted-probes.txt and H388/kept-probes.txt.
- TEMPDIAG: rg finds zero occurrences in the live tree.
- Stage: H388/stage/stage.json (34 bases = live sha256 now), tree under H388/stage/tree.

## Simulation and parse checks done
- Python simulation of the gate rules over the stage tree (H388/simulate-gate.py) against live: 0 rows (the policy file, the gate source and the test file produce no refusal; the test file is exempt).
- rustfmt parse on staged .rs, gofmt -e on staged .go, node --check on staged .js/.mjs/.cjs: clean (one rustfmt error is the child module `response.rs` not being in the stage, same on live).
- Regex check: the debug print patterns match all positive samples and none of blueprint(), fingerprint(), obj.print(), console.table(), eprintline.

## H341 (important)
- H341's stage is stale against live: 8 of its 36 bases changed since it was staged (4 are land gate files: live has landBaselineSplitV1, limitsCheckV1, the baseline and debug gates that H341's copies would revert). Landing H341 as staged would revert live work.
- H388 therefore carries the 5 land files rebased on LIVE (gate, policy, schema, texts, test) and supersedes H341's copies of them. Land H388 for those; H341 should drop its five land files (its product print removals and the non-land files can still land after a rebase). H341 should be re-staged. Also H341's `debugAllowPaths` fixture entries are not needed: fixtures under `/🧪️tests/` are exempt by segment.
- H341's stale `✏️s/.../draw/🧪️tests/🌐️browser/🟦️.mjs` base is also changed; not touched by H388.

## Decisions (deviations from the brief)
- Added-lines semantics: the gate refuses only lines a changeset adds (multiset diff against the live file). With whole-file semantics, the 4717 existing raw prints in non-test product code (mostly CLIs, teaching generators, codegen) would refuse every landing that touches those files. Existing TRACE probes that stay in place therefore do not block (they are not new).
- Raw prints are allowed in test-only files (`/🧪️tests/`) and in CLI output boundaries (`/⌨️cli/`) instead of a new logging module; no new logging API was written. Debug output that a module needs goes behind an off-by-default flag, and the new line must then be allowed by segment or refactored through the declared output API.

## Open items (48 TRACE probes kept; see H388/kept-probes.txt)
- 17 probes are fault or user-facing reports (catch-less error reports such as `failed`, `unavailable`, `stalled`, `overran`, `subscriber failed`, `must be`, lease-pool eviction). They need a declared error channel or an off-by-default flag, not deletion.
- 9 are CLI output or usage errors (semio inspect/verify, native-entrypoint `--scale` usage errors, trinity shell loader, brep bench, space open): the tag should be stripped, the output kept.
- 4 catch/else branches (oracle and unsolicited-feed error logs), 4 multi-line statements (Go comments/analysis, cargo test child), 4 preceded by a non-statement line (for example an arrow or if-without-braces), 10 print is not a standalone statement (one-line `run()` bodies in script.ts are handled, the remaining ones are in a flag-guarded `if (diagnosticsStamp === true)` or an object property).
- The thread_local throttled probes in session-api (`rebind`, `read early-progress`) keep their counters: remove together with the counters, owner decision.
- Rust unused-variable warnings may appear where a removed probe was the only reader of a local (no deny(warnings) found in the crates scanned; the train's cargo check decides).
- Not run: `repo land check` (cas volume full, load 48), TS typecheck, cargo check, bun test of the land gate file. All must run through `repo land check <stage dir>` on the train or in the proof window.
