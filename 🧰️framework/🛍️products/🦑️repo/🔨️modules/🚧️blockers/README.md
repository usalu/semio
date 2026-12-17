# 🚧️ Blockers

Fleet blocker reports: a worker reports what blocked or slowed it with a typed suggestion, the same
blocker reported again is confirmed instead of duplicated, the coordinator triages and ranks them,
and anyone resolves them. Event-sourced (CQRS): commands append `blocker.report`, `blocker.confirm`,
`blocker.triage` and `blocker.resolve` to one append-only log per machine at
`.🧬semio/🦑️repo/🚧️blockers/<origin>.jsonl` (the `📡️events` store, `semio.event/1` records); queries fold
every origin log into the ranked projection. The wire shapes live in `🧬️schema/🔣️.json`; the kinds are
registered in `📡️events/🧬️schema/🔣️event-kinds.json`.

## 📦️ Packages

- `📦️packages/🦀️rust` — `semio-framework-repo-blockers`
- `📦️packages/🟦️typescript` — the TypeScript twin: the domain (`🟦️.ts` and one `🟦️.ts` per Rust module folder, with the store and its `.lock` sidecar lock in `🗄️store`), the command entry `⌨️command/🟦️.ts` and the script `📜️script.ts`

## 🟦️ TypeScript twin and the fallback entry

A worker whose installed `repo` is older than `repo blocker` (`repo blocker` is an unknown subcommand) uses the TypeScript entry with identical flags, answers and log; the launcher runs TypeScript from the shared worktree:

```bash
repo ./🧰️framework/🛍️products/🦑️repo/🔨️modules/🚧️blockers/📦️packages/🟦️typescript/📜️script.ts report|confirm|triage|resolve|list|show [flags]
```

Both implementations read and write the same `<origin>.jsonl` byte for byte: the record and the `.stage` files of the `📡️events` store, the checksum over the exact data text and the `.lock` sidecar, which both take with the system file lock (`flock`, `LockFileEx` on Windows) so a Rust and a TypeScript writer on one machine exclude each other. The vocabularies and the replay gate are read from `🧬️schema/🔣️.json` at runtime. The entry finds its checkout by walking up from the working directory (`.git` and `.🧬semio`) and refuses outside one.

## 🛡️ Replay

Every replay decodes each payload against `🧬️schema/🔣️.json` (members the schema declares, required
members, types, blocker id and fingerprint patterns, the triage invariants) before the projection
applies it. A line that fails (also: an origin that is not its stream, a report whose id is not
`<origin>-<sequence>`, a `duplicateOf` of itself, of an unknown blocker or one that closes a cycle) is
not applied and comes back as a `Warning` with its origin, sequence and a bilingual message. A worker
without the `repo` binary may append a record by hand; the warning tells it what to fix. The closed
vocabularies are the `NAMES` of the model enums; the GraphQL schema, the CLI help and the MCP tool
schemas derive from them and a unit test holds them equal to the schema.

## 🧪️ Tests

One `🥒️.feature` per case under `🧪️tests/` with an adapter per implementation, run through the
`🧪️test` harness, driven by `🧪️tests/🧫️fixtures/📥️scenarios.json`; the expected answers are computed by the
independent Python model in `🔮️oracles/🐍️.py` (`jsonschema` judges the schema, `hashlib` the
fingerprint) and registered in `🔮️oracles/🔣️.json`. The adapters share `🧪️tests/🧰️support`.

`🗃️report-confirm-dedupe`, `🏅️ranking`, `⚖️triage-resolve-lifecycle`, `🧾️schema-conformance`,
`🛡️replay-validation`. Every case has a `🟦️.ts` adapter next to its `🦀️.rs` one, driven by the same fixtures. `🧪️tests/🔬️unit/🟦️.test.ts` (`bun test`) holds the TypeScript twin against `🔬️expected.json`, has the oracle judge every line the twin writes (`🔮️oracles/🧾️lines.py`) and, with `SEMIO_BLOCKERS_NATIVE_REPO=<native repo binary>`, proves the twin and the Rust binary read each other's log, list identically, answer the same bytes and serialize on the one lock.

`repo ./📜️script.ts test` (in `📦️packages/🦀️rust`) runs the cargo tests and then verifies the
oracle with the repository's pinned Python; `jsonschema` is pinned in `🔮️oracles/requirements.txt` and
checked by the oracle. Regenerate the expected answers with the same interpreter (`.venv/bin/python`
on macOS and Linux, `.venv\Scripts\python.exe` on Windows):
`<python> 🔮️oracles/🐍️.py --write`; without `--write` it verifies.
