# 📦️ Patch 14: the output style and the capacity advice of our own install

Place: after 13, before 9b. It needs none of the other patches and can go live alone. TypeScript, JSON and one Python test file; no Rust source changes, but `repo-cli` embeds the changed schema (`current_plan.rs`, `RECOVERY`), so it compiles again.

## What was wrong

1. `repo run repo-mcp:install … --output=static` was refused. The commands that run without the project graph (build and install of `repo` itself, cache resets, maintenance) knew only `--output=stream`. An unknown word used to mean "not my command" and went on to ordinary planning; since `../native-run/4-recovery-flags.patch` it is refused, and a valid style was refused with it.
2. The advice "the dependencies store is above its cap" could not appear any more. It was tied to a plan request, and the install has none, because it runs without the graph.

## What the patch does

- All three styles (`stream`, `stream-without-prefixes`, `static`) are accepted, with `=` or as two words. Others, such as `json`, stay refused. The schema is the only list. The style is accepted but has no effect on these commands: they have one output.
- The refusal now lists every accepted word; before, it left out the options such as `--skip-cache`.
- `invocationRouteV1` says once which way a command takes: planned, without the graph, or neither. The install gets the advice before it starts, also when typed without options. `--exclude-dependencies` (publish only, no build) gets none.
- Tests that still expected "not my command" for refused words now expect the refusal (maintenance, Cargo and Python dependencies).
- The order "advice, then command" was tested by searching the source text; it is now tested by running it.

## Checked, on macOS, in a partial copy of the live tree

| Test file | Before | After |
| --- | --- | --- |
| dependency-capacity | 17 pass, 3 fail | 27 pass |
| recovery, argument cases with the Python reading | not run (no interpreter set) | 4 pass |
| recovery, dependencies | 2 pass, 2 fail | 4 pass |
| recovery, maintenance | 1 pass, 1 fail | 2 pass |
| recovery, main file | 10 pass, 2 fail (both for files missing in the copy) | 11 pass, 1 fail |
| recovery, tool | not run | 2 pass |
| door, snapshot door, lane | 16, 2, 2 pass | the same |
| invocation plan | 15 pass, 7 fail | the same 7 fail |

On a full copy with `cacheable-outputs`, 7d, 12, 13, 14, 16 and 17 (23 Dec, noon): the main file 12 of 12 with `17-capture-test.patch`; the invocation plan 21 of 22. The one failure there is the place of the copy: a lease path in it is longer than 256 characters. No real install was started. Nothing ran on Linux or Windows.

Patch 10 changes the default tool, so its part for the dependency-capacity cases was cut again on top of 14; the 27 tests also pass with `semio` as the default.

## Seen, not changed

- `grow.test.ts` could not load: see `16-retired-grow-test.patch` in `README.md`.
- Left over from the same retired commands: `growTargets` and `growEnvironment` in `🧹️disk-watermark/🔣️.json` still name `cache-grow-rust` (only the type and the schema mention them, no code reads them), and `automaticRustReclaim` in the recovery schema is read by nothing.
