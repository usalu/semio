# 🟦️ Blockers TypeScript twin

Module `🧰️framework/🛍️products/🦑️repo/🔨️modules/🚧️blockers/`. Why: the 19 fleet workers run an older installed `repo` that cannot be reinstalled (g1-server-3), so `repo blocker` is unknown there. The launcher does run TypeScript from the shared worktree, so the module has a second implementation that reads and writes the same per-origin log byte for byte.

## Design

- One `🟦️.ts` per Rust module folder (`📐️model`, `🔑️fingerprint`, `🏷️origin`, `🛡️replay`, `📈️projection`, `🪞️wire`, `🗄️store` + `🗄️store/🔒️ownership`), re-exported by `🚧️blockers/🟦️.ts`; the command is `⌨️command/🟦️.ts`, the entry `📦️packages/🟦️typescript/📜️script.ts`.
- Vocabularies, event kinds, the member sets and `required` lists of the replay gate come from `🧬️schema/🔣️.json` at runtime (JSON import); only the severity weights, the stop words and the score constants are code, as in Rust.
- Origin: `SEMIO_FLEET_ORIGIN`, then `originId` of `.cache/f/machine.json` routed with `machinePathV1` (the TS machine-state twin), then the normalized host name.
- Store: `semio.event/1` lines in declaration order (`schema,sequence,id,kind,data,checksum`), checksum = sha256 of `schema NUL sequence NUL id NUL kind NUL <exact data text>`. `data` is read back as raw text (a tiny member scanner), so a Rust-written payload checksums identically. Stage (`.stage`, `.stage.next`) and recovery follow the Rust store step by step; the append id `<kind>:<origin>-<sequence>` makes a concurrent same-origin writer a `duplicate` that is retried (5 attempts).
- Lock: the `<log>.lock` sidecar, created `0600` without following links, locked exclusively with the existing physical lock backend `🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts` (`flock` on macOS/Linux through bun FFI, `LockFileEx` on Windows); that is the lock `semio-framework-physical-lock` takes in Rust (`File::try_lock` = `flock`), so Rust and TypeScript writers serialize.
- JSON answers: `valueJson` writes what `serde_json::Value` writes (compact, members sorted by UTF-8 bytes, the float `score` keeps `.0` / uses the exponent form below 1e-5).
- Command: same verbs, flags (`--evidence` repeatable, `--claude-code`/`--sonnet-5-5` style switches, `--json`), same bilingual refusals including the `graphql errors: [blockerReport: …]` wrapper and the human table (`{:.1}` ties to even). Agent: `--agent`, else the current agent session (TS twin), else the client, else `agent`. Ticket: validated and normalized like Rust; `SEMIO_TICKET_DIR` is the default except for `triage`. The root is found by walking up to the outermost directory with `.git` and `.🧬semio` (like the agent-session worktree finder); outside a checkout the command refuses (the fix of g1-server-39 on this path).
- Difference on purpose: repeated `--evidence` keeps every value (the Rust CLI keeps only the last one, as seen in the smoke test).

## Commands

```bash
repo ./🧰️framework/🛍️products/🦑️repo/🔨️modules/🚧️blockers/📦️packages/🟦️typescript/📜️script.ts report --severity=degrading --category=test --summary="…" --suggestion="…" --suggestion-kind=fix --scope=fleet
repo ./…/📜️script.ts confirm|triage|resolve|list|show …
bun test 🧪️tests/🔬️unit/🟦️.test.ts          # SEMIO_BLOCKERS_NATIVE_REPO=<native repo> adds the cross tests
repo test-file 🧰️framework/🛍️products/🦑️repo/🔨️modules/🚧️blockers/🧪️tests/🔬️unit/🟦️.test.ts
```

## Results

- Python oracle: the twin's steps, queries, rows, warnings, events, fingerprints and similarities equal `🔬️expected.json` for all four scenarios; `🔮️oracles/🧾️lines.py` (new, `jsonschema` Record check + checksum + sequence + origin) accepts every line the twin writes.
- Native binary (`target/debug/repo`, temp roots, `SEMIO_FLEET_ORIGIN=xtest`): Rust writes, TypeScript lists the same rows; TypeScript writes, Rust replays without warnings; the same `report` writes the same bytes up to `at` and checksum; 13 verb invocations (human, `--json`, refusals, exit codes) answer identical bytes; a TypeScript lock holder makes the Rust appender wait (>= 1 s); 8 concurrent Rust and TypeScript confirms leave one gapless valid log.
- `bun test 🧪️tests/🔬️unit/🟦️.test.ts`: 13 pass with the native binary, 8 pass and 5 skip without it; through `repo test-file` (snapshot lane, stale launcher): passed.
- Five `🟦️.ts` harness adapters (`subject`, same scenario ids as the Rust adapters) next to the features; their projections were run directly against the fixtures (the harness run of the features was not done).
- Real store, stale installed launcher, from the checkout root: `repo ./…/📜️script.ts confirm g1-server-3` (genuine: fleet workers lack `repo blocker`) and `report` (g1-server-41: `repo test-file` lane takes about a minute under churn and has no jsonschema); `list --all --json` of the TypeScript entry equals the Rust binary's listing (31 rows, scores rounded) including the Rust-written entries.

## Other changes

- `.agents/skills/blockers/SKILL.md` and `🚧️blockers/README.md` name the fallback entry.
- Hook nudge (Rust `🪝️hooks/🔶️dispatch-and-formatting/🦀️.rs`, Go `🪝️hooks/📦️packages/🐹️go/🧭️payload/🐹️.go` and its twin `💻️client/⌨️cli/📣️hook-event-resolvers/🐹️.go`) names the fallback entry and treats a failing fallback run as trivial; the hook-result-formatting adapters (Rust, Go) project `mentionsFallbackEntry` and the feature step says so. Not compiled (the repo build is the blocker); `gofmt` is clean.
- `📋️build-owners.json` row `@semio-tech/repo-blockers-ts` (`packages: []`, no package.json, so no lockfile change) and `📦️packages/🟦️typescript/📋️project.json` with a `test` target.

## Open

- The harness `🥒️.feature` run of the TypeScript adapters and `workspace:verify build-owners` were not run; the Rust/Go hook edits are not compiled.

## Harness

Python oracle adapters wire the registered oracle `jsonschema-repo-blockers` into the five cases.
- Each case has a `🐍️.py` next to its `🥒️.feature` that returns `Adapter("python")` with `.oracle(<scenario id>, handler)`; the handlers live in `🧪️tests/🧰️support/🔮️oracle/🐍️.py`.
  They load `🔮️oracles/🐍️.py` by path, build the expected answers, judge them with `jsonschema` (`conform`) and project the shape the subjects project.
- Fixed a breach the harness exposed: `🗄️store/🔒️ownership/🟦️.ts` called `tryLock()`; the physical lock backend now requires a mode, so every TypeScript write failed with `store`. It calls `tryLock("exclusive")`.

Command per case (one file per call, about 3-7 min under load):

    SEMIO_PYTHON="$PWD/.venv/bin/python" SEMIO_LANGUAGE=en repo test-file "🧰️framework/🛍️products/🦑️repo/🔨️modules/🚧️blockers/🧪️tests/<case>/🟦️.ts"

`SEMIO_PYTHON` is needed while `repo dependencies ensure` is blocked by a peer holding the dependency store: the system python has `jsonschema` 4.25.1 and the oracle pins 4.26.0.

Results (TypeScript subject against the Python oracle, differential and conformance rows):

| Case | executed / passed | parity |
|---|---|---|
| 🗃️report-confirm-dedupe | 4 / 4 | 2/2 |
| 🏅️ranking | 2 / 2 | 1/1 |
| ⚖️triage-resolve-lifecycle | 2 / 2 | 1/1 |
| 🧾️schema-conformance | 4 / 4 | 2/2 |
| 🛡️replay-validation | 2 / 2 | 1/1 |

The overall `test-file` verdict is still FAILED for all five because the Rust subject host preparation exits 2: the installed `repo` is older than the checkout's Cargo contract (`stale-binary-contract`; reinstall with `repo run repo-mcp:install`, the log is `~/.local/share/semio/repo/reinstall.log`). Nothing in the cases is skipped or weakened; rerun after the reinstall to include the Rust parity.
