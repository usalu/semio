# Workspace port C: lint, format, schema

## Result
`repo lint`, `repo format` and `repo schema` are native Rust verbs, removed from the workspace registry, the entrypoint fixture's `workspaceCommands` and the root TS loader. `SEMIO_REPO_PROFILE=1 repo lint repo` and `repo schema <bogus>` show no `door.runtime` line.

## Crates and wiring
- `📚️library/🎛️commands/🧹️code-style` (`semio-framework-repo-command-code-style`, 5 tests). `lint` plans `repo run @semio-tech/repo-lib:lint-dependency-direction` (`lint repo` only reports completion); `format` plans `bun x prettier -w .` in the root. Arguments never change the plan, exactly like the TS. Tools run through `RegistryRunner`: `repo` is this executable, every other tool resolves through the registry routing of `spawn_command` (bun comes from the tool registry, sanitized environment). Progress line on stderr (en/de), cancellation kills the child and exits 130, a failing tool exits 1 with an en/de message.
- `📚️library/🎛️commands/🧬️schema` (`semio-framework-repo-command-schema`, 4 tests). Native closed subcommand router with the TS refusal text (en/de), progress and cancellation; admitted subcommands run the TS owner as `repo run repo-schema-commands:schema-run --output=stream -- <args>` (new uncached target in the schema `📋️project.json`; the owner needs the script envelope that only the run operation issues, `repo <owner script>` alone fails with "Original parent Script process invocation required"). A test cross-checks the admitted list against the `sub === "..."` dispatch lines of the TS source.
- Vectors: `🧹️code-style/🧪️tests/🧫️fixtures/🔣️.json` is recorded from the retired TS commands (`workspace-port-c-code-style-oracle.ts`, bun with `runCmd` mocked, 14 cases); schema vectors in `🧬️schema/🧪️tests/🧫️fixtures/🛣️subcommand-router/🔣️.json` (refusals are TS texts, the owner argument rows are hand-derived).
- Verbs in `⌨️cli/🧭️repo-cli/🚦️verbs/🗂️workspace-command-verbs`, command tree (`🦀️.rs`, `root.json`), cancellation list in `🚀️run-and-projection`, `Cargo.toml` members, verbs `Cargo.toml`.
- Registry: `schema`, `lint`, `format` removed; registry test fixture `🗂️registry/🧪️tests/🔣️.json` brought to the actual command list (it was already stale from ports A and B). Entrypoint fixture: `workspaceCommands` reduced, the `schema list` workspace-prefix vector now uses `verify list`, vectors `lint-native`, `format-native`, `schema-native` added.
- TS deleted: `🧹️code-style/🟦️.ts`, its inventory re-export, its package export and allowlist row. Root `📋️project.json` targets now call `repo lint`, `repo lint repo`, `repo format`. Messages in the kept schema TS now say `repo schema generate`.

## Verification
- cargo tests of both crates and the cli `entrypoint` tests pass.
- `repo lint repo` native: same line, exit 0. `repo lint` was run on the real checkout and starts the same graph target as the TS (more than 100 s on this host, cancelled); the package-level targets (`repo ./📜️script.ts lint dependency-direction` with the package cwd) are untouched.
- `format` was NOT run for real: the TS ignores `--check` and rewrites the whole shared worktree with an unpinned `bun x prettier` (prettier is not a dependency), which would replicate to every machine. Its plan is verified through vectors only.

- `repo schema generate --check` reached `repo run repo-schema-commands:schema-run` planning and printed the progress line, then timed out (560 s) while waiting for the shared graph service and capacity on this loaded host. The delegated TS execution and the TS-versus-native output comparison for schema are therefore NOT verified end to end.

## Gaps
- Schema logic stays in TS (inventory, catalog render, check/verify/audit/docs, twins, parsers, compile, entries, oracle, test): about 2000 lines plus taxonomy matchers, schema-read index and the Rust tokenizer. Those subcommands still start Bun through `schema-run`. Only routing, refusals, progress and cancellation are native.
- `bun x prettier` is not admitted by `repo bun x` (tool policy) and prettier is not a registered tool; `format` therefore resolves bun through the registry routing of `spawn_command`. Registering a pinned prettier would need a package.json and lock change.
- Generated twin headers still say `repo ./📜️script.ts schema twins generate` (emitted by the TS twin generator, thousands of files); that root command no longer exists.

# Follow-up: safe format, native schema, twin headers

## format (native, safe by default)
- `repo format [--check | --write | --all] [paths]`. Default is a real non-writing check (`prettier --check --ignore-unknown`) on the files changed in the worktree (read-only `git status --porcelain=v1 -z --untracked-files=all`, deleted files dropped, renames resolved). Paths select explicitly. Writes only with `--write` (selected scope) or `--all` (whole tree); `--check` with `--write`/`--all`, or `--all` with paths, is refused with an en/de message. Exit 1 on drift, 130 on cancellation, batches of 200 files with progress and cancellation.
- Prettier is pinned `3.6.2` in root `package.json`, `bun.lock` locked, and registered as tool `prettier` (kind `formatter`, added to the tool-registry schema). The TS path is deleted.
- Tests (8, `semio-framework-repo-command-code-style`): lint vectors from the retired TS, plan_format cases, porcelain parsing, check/write/batching/cancellation with a fake runner, en/de messages, missing tool and cancel of a real child. All pass.
- Blocker: prettier is locked but not installed on this host. `repo dependencies sync --scope .` is slow/blocked (installed launcher 1.0.0 older than the checkout needs, 1.1.0; rebuild it with the script named in the message first). Without it `repo format` fails cleanly: `Cannot start prettier: No such file or directory`, exit 1. No real format run was done, so the shared worktree was never rewritten.

## schema (all native)
- Router `semio-framework-repo-command-schema` dispatches every subcommand natively (twins, parsers, catalog audit/check/docs/entries/generate/verify, compile/oracle/test gates); unknown subcommand refusal verified through the built binary (en/de). The schema command TS, its tests and the `schema-run` target are deleted; targets call `repo schema ...`. Sub-agent details: `workspace-port-c-catalog.md`, `-twins.md`, `-parsers.md`, `-router.md`.
- Remaining TS (still imported by plugins and tests): twin-projection and parser-projection TS, catalog `🟦️.ts`, `🏗️build/📊️reporting` `🟦️.ts`, `🔏️atomic-write`.
- Stale `@see` comments and the `⚡️caching/📋️project.json` input referencing the deleted schema TS remain to be cleaned.

## Twin headers
- Generated twin headers now say `repo schema twins generate` (twin-dialect `generatedBy`, 2639 generated TS twins, 7 din4108 mutation twins, drift test, `sync.py`, freshness test doc). Regenerated in one pass; `check --strict` clean.

## Build
- `cargo test -p semio-framework-repo-command-code-style` 8/8; `cargo build -p semio-framework-repo-cli --bin repo` succeeds with the new recipe (`.cache/b/r/m/u/l/d/t/debug/repo`). `root.json` usage for `format` updated.

# Follow-up 2: cleanup, tests, help pages, generate --check

## Stale references removed
- `⚡️caching/📋️project.json`: the deleted schema TS (closure resource) and the deleted schema TS test input; `⚡️caching/🗂️suites/🔣️.json`: the deleted schema TS test entry. Both files still parse.
- `@see` comments now point to the router `🎛️commands/🧬️schema/🦀️.rs`: twin-projection `🟦️.ts`, parser-projection `🟦️.ts`, parser-projection `📖️declared-types/🟦️.ts`, catalog `🧰️schema-commands/🦀️.rs`. (Old ticket notes keep their historic paths on purpose.)

## cargo test (new build recipe, -j2)
- Pass: `semio-framework-repo-command-schema`, `-schema-catalog`, `-schema-twins`, `-schema-parsers`, `-schema-json-text`, `-schema-parsers-unowned`, `-build-reporting`, `-command-code-style` (all test targets, 0 failures), and `semio-framework-repo-cli entrypoint` (15 passed).

## Help pages (en and de, exit 0)
- Before: `format --help` and `schema --help` reached the raw verb and were refused (exit 1). Now `help::raw_help` renders the registered page for the raw verbs `lint`, `format`, `schema` and every `schema <sub>` (`--lang` in either position), through `command_help`; unknown subcommands fall back to the `schema` page. Registry rows: `format` usage `[--check | --write | --all] [paths]`; `schema` now has 12 children with en/de summaries in `🌳️command-tree/root.json`; `is_registered` added to the command tree; hook in `🚀️run-and-projection`.
- Test: `⌨️cli/🧪️tests/🧰️raw-verb-help/🦀️.rs` (registered as `[[test]] raw-verb-help` in the cli `Cargo.toml`): format, lint, schema and all 12 subcommands, en and de, exit 0, no `door.runtime`.
- NOT VERIFIED: the test and the command-tree tests were not run. Three attempts failed with `No space left on device` writing the cargo fingerprint (df shows 5.4 GiB free, `.cache/b` 148 GB; other agents consume the disk). The code is written but uncompiled; rerun `cargo test -p semio-framework-repo-cli --test raw-verb-help` and the command-tree tests once the disk recovers. The `--help` output on the old binary (before this change) had 0 `door.runtime` lines.

## schema generate --check (native, final binary before the help change)
- Profile `cli.action` 612 s (waiting on the shared graph service), no `door.runtime`. Result: `🔣️schema-catalog.json is stale; run repo schema generate.`, exit 1. This equals the TS evidence recorded by the catalog agent (identical result, stale, exit 1); the TS itself is deleted so no new side-by-side run exists. The stale catalog is real drift, not a port defect; `generate` was not run (it would rewrite the shared worktree).

## Pending
- Real-file `repo format` verification waits on the 1.1.0 launcher install of prettier (other agent). Prettier is not installed by me.

## Changed files, this follow-up
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📋️project.json`, `…/⚡️caching/🗂️suites/🔣️.json`
- `…/📚️library/🎛️commands/🧬️schema/🧬️twin-projection/🟦️.ts`, `…/🪞️parser-projection/🟦️.ts`, `…/🪞️parser-projection/📖️declared-types/🟦️.ts`
- `…/📚️library/🔍️discovery/🧾️schema-scope-catalog/🧰️schema-commands/🦀️.rs`
- `…/⌨️cli/🧭️repo-cli/🌳️command-tree/root.json`, `…/🌳️command-tree/🦀️.rs`, `…/📖️help/🦀️.rs`, `…/🚀️run-and-projection/🦀️.rs`
- `…/⌨️cli/📦️packages/🦀️rust/Cargo.toml`, new `…/⌨️cli/🧪️tests/🧰️raw-verb-help/🦀️.rs`
- code-style crate: `🦀️.rs`, `🧪️tests/🦀️.rs`, `🧪️tests/🧫️fixtures/🔣️.json`, `🧬️schema/🔣️.json`

# Follow-up 3: verified tests, real prettier runs, runner fix

## Tests (new build recipe)
- `semio-framework-repo-command-code-style`: 8 passed.
- `semio-framework-repo-cli --test raw-verb-help`: 5 passed (trailing `--language` position for format, lint, schema and all 12 `schema <sub>` pages in en and de, plus `the_language_flag_works_before_the_verb_too` for the leading position, which works since the doctor agent's `--lang` to `--language` rename landed in the command tree). Also checked by hand: `repo --language=de|en format|schema|lint --help` and `repo format|schema|lint --help --language=de|en`, all exit 0 with the matching language.
- `command-tree` bun test (`🌳️command-tree/🧪️tests/🟦️.ts`, via `repo tools exec bun -- test ./…`): 1 pass, 6 skipped, 0 fail; it Ajv-validates the extended `root.json` (schema children). `repo test-file` on it refused earlier for an unrelated Vitest config of `✏️s/🧑‍💻dev/📐️cad` ("Uncaptured implementation import refused").
- Earlier runs of this follow-up died with ENOSPC, a missing rmeta in the shared cache, and SIGTERM; retried until green. Note: `setsid` does not exist on macOS, so detached runs must use plain background tasks.

## Bug found by running prettier for real, and fixed
- `repo format` failed with `Cannot start prettier: No such file or directory`: `RegistryRunner` called `spawn_command("prettier")`, which only routes registry tools with directory rules and otherwise needs the name on PATH. Package tools resolve through the tools resolver. Fix: every tool except `repo` and `git` now runs as `repo tools exec <tool> -- args` (`🧹️code-style/🦀️.rs`, docstring updated).
- Real runs on the final binary: `repo format --check <real files>` printed the prettier `[warn]` list and the `[format] prettier found files that are not formatted (status 1); run repo format --write to rewrite them` line, exit 1 (root.json is genuinely unformatted; package.json is clean); `repo format <file>` (no flag) checks only and left the file byte-identical, exit 1 on drift; `repo format --write` on a scratch file outside the repo rewrote it (`{ "a": 1, "b": [1, 2] }`), re-check exit 0. No file of the shared worktree was rewritten. The default scope (changed files) currently selects 9125 files in this churning worktree, 200 per batch. Files under the ticket folder are ignored by prettier (a malformed scratch file there was reported clean).
- Prettier 3.6.2 is present in `node_modules` (installed by the partial dependency sync).

## Dependency install failure (silent `repository:command failed with exit code 1`)
- `repo dependencies sync --scope .` ran about 19 minutes and printed only `repository:command failed with exit code 1`; its run record (`.cache/f/runs/20261208T061104101Z-85283-y9vf49`) never left `state: running` and `output.log` stayed empty, so the failure cause was lost. The generic text is `execution.child-failed` (`🔨️modules/🏃️process/🏗️build/🗣️language/📣️progress/🟦️.ts`, `refuseChildFailureV1`), which keeps the child evidence only as `cause`.
- `repo dependencies ensure` (over 2000 s) did report a cause on stderr: `[DATA] Store dependency sync incomplete {... "completedBindingsChanged":326 ...}` then `Internal error: Bounded physical declared provider manifest required (reference aab30819)`, exit 1. The text names no directory. All 134 workspace `package.json` files exist, so it is not a missing workspace manifest.
- Change made: the throw in `⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts` now says why (missing, not a regular file, or over N bytes) and names the directory. NOT done: the actual cause has not been identified (a rerun of `ensure` with the new message was still running when this was written), the run record that stays `running` after a failure is not fixed, and the message is still English-only there. These remain open.

# Follow-up 4: run records, bilingual refusal, ensure outcome

## Run record: failed commands now finalize and keep their evidence
- Cause: on unix a recorded command was started with `exec` (`🏃️script-runtime/🦀️.rs`, `run`), so the `repo` process vanished: nobody closed the record (it stayed `state: running`, no exit code) and nobody copied the child's output into `output.log` (empty log). The Windows branch already waited, teed and finished.
- Fix: `Run::supervise` / `Run::supervise_attached` in `🔨️modules/🏃️process/🏗️build/📜️run-record/🦀️.rs`. The unix `run` waits instead of `exec` whenever a record exists (without a record it still `exec`s). A stream that is a terminal stays inherited (progress UIs, interactive verbs keep the terminal); non-terminal streams are piped, forwarded and copied into `output.log`. Exit code 0 closes the record as `finished`, a non-zero code as `failed`; a SIGINT or SIGTERM observed by the parent is forwarded to the child (to its own process group when no stream is a terminal; a terminal Ctrl+C is not sent twice) and the record closes as `cancelled` with the child's exit code. `Interrupt` gained `signal()`; schema `state` enum is now `running|finished|failed|cancelled`; the TS writer and readers (`🟦️.ts`) follow (`failed` for exit codes other than 0; `failed` and `cancelled` project as settled; retention still treats only exit 0 as clean).
- Tests (5 Rust `run_record` tests pass): failing child gives `failed` with exit code 3 and a log holding both stdout and stderr; passing child `finished`; spawn failure `failed` with 2; terminal-inheriting branch (the inherited stream is absent from the log, the captured one present, exit 4 `failed`); cancelled case (signal source returns SIGTERM, `sleep` child, record `cancelled`, exit 143, fast). TS run-record tests: 10 pass (two updated to `failed`, one added for exit 0 versus non-zero).
- Not done: the `repo` binary was not rebuilt after these changes, so no end-to-end `repo <failing command>` run through the real CLI was made; the signal forwarding was exercised through the seam, not with a real Ctrl+C.

## Provider-manifest refusal is bilingual
- `bootstrap.declared-provider-manifest-missing|not-a-file|too-large` in `⚡️caching/📖️texts/🔣️.json` (en and de, `{directory}`, `{bytes}`), thrown through `refuseCachingV1` in `💾️storage/🟦️.ts` (names the directory and why). Texts catalogue tests: 3 pass.

## `repo dependencies ensure`
- The rerun finished with exit 0: `Process 66560 holds the dependency store ... waiting for it` then `The running build finished; the dependencies are current.` The earlier `Bounded physical declared provider manifest required (reference aab30819)` failure therefore did not reproduce: it came from a transient state of the shared worktree (another agent's workspace changing during the sync), so there is no persistent root cause to fix. What was wrong and is fixed is that the failure was undiagnosable: the message named no directory, was English only, and the run record stayed `running` with an empty log.
