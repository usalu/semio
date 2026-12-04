# Frozen Task Execution in the Repo Tool (2026-12-04)

## Problem

`repo run <project:target>` ran in `digest` mode: the graph was read from the captured snapshot, the task then ran on the live, replicated tree. A 7 h Play release saw Cargo manifests and sources change mid-build.

## Design

The snapshot machinery already had a `root` mode (used by `test-file`, `typecheck`): the command runs in a child whose checkout is the immutable lane, the lane lease is held for the child's whole life, `SEMIO_MACHINE_STATE_DIRECTORY` stays the live machine's `.cache`, lock files are adopted back. Nothing new was needed for graph, execution, lease or machine state. What was missing: a way to choose `root` mode for `run`, and a way to land declared outputs in the live tree.

1. Schema first: `metadata.semio.executionSource` on a task (`ExecutionSource` in `🧬️schema/📋️project/🔣️.json`): `{kind: snapshot|live, roots?: [top-level folders]}`. `roots` adds checkout folders the Play closure needs beyond the default snapshot roots (`♻️mit-bestand`, `🧪️tests`, `.config`, `.cargo`, `media`); they select a dedicated lane `source-<hash>`.
2. CLI: `repo run <task> --source=snapshot|live` (catalogue flag, en+de help). The option wins over the declaration; without both the behaviour is unchanged (digest graph, live run). `--source` is taken out of the argv by the door (`🚪️door/🏃️main`), so the child and every later parser never see it. `--source=snapshot` with `SEMIO_SOURCE_SNAPSHOT_MODE=off` is refused (exit 2); a declared snapshot with `off` runs live (explicit opt-out).
3. Resolution (`📸️snapshot/🎯️source/🟦️.ts`): owner registry `📋️build-owners.json` -> manifest -> target. Unknown task with the option, invalid declaration, and pattern or checkout-escaping outputs are refused before anything starts, in both languages.
4. Outputs: the lane is discarded, so a snapshot task must declare literal outputs (`{projectRoot}/...`, `{workspaceRoot}/...`; no globs). On exit code 0 `snapshotRunV1` publishes them: every file below an output is copied atomically (temp file + rename) to the live tree, stale live files below a declared folder are removed, the written hashes join the "own writes" so the verdict never calls them an outside edit, and the published paths are removed from the lane if they were not part of the cut. A publication failure turns exit 0 into 1. Undeclared writes stay in the lane and are dropped at its next capture. Machine-wide products (CAS, cohort store, `.cache`) are written live as before; absolute paths such as the `release-export` destination are written directly.
5. Play: `build`, `release-verify`, `release-export`, `test-release` of `@semio-tech/semio-tech-play` declare `executionSource` snapshot with the roots above. `build` publishes `🏢️semio-tech/🎡️play/.🧾️store/build.json`.

## Files

- `📸️snapshot/🎯️source/🟦️.ts` (new): option parsing, plan, lane, limits, publication.
- `📸️snapshot/🟦️.ts`: `publish` request field, publication after the child, exit code.
- `📸️snapshot/🚪️door/🟦️.ts`: plan -> `root` mode, lane, limits, `source.chosen` notice.
- `🚪️door/🏃️main/🟦️.ts`: strips and validates `--source`.
- `📸️snapshot/📖️texts/🔣️.json`: `source.*`, `output.*` messages (en+de).
- `⚙️operations/🔣️catalog.json` + regenerated `🧪️tests/🧫️fixtures/📖️help/🔣️.json`.
- `🧬️schema/📋️project/🔣️.json`, `🏢️semio-tech/🎡️play/📋️project.json`.
- Tests: `📸️snapshot/🎯️source/🧪️tests/{🟦️.ts,🔣️.json,🐍️.py}`.

## Tests (oracles)

JSON fixture shared with a Python oracle: `argparse` parses `--source` (options), `posixpath` resolves outputs, `hashlib` hashes published files; Ajv validates `ExecutionSource` declarations and the four Play targets. Also: real Play registry plan, door routing (root mode + lane + publish vs `--source=live` digest).

Run: `repo test-file -- "<path>/📸️snapshot/🎯️source/🧪️tests/🟦️.ts"`.

## Run the Play release frozen

```
repo run @semio-tech/semio-tech-play:build --configuration=release
```

(`--source=snapshot` is implied by the manifest; add it explicitly if wanted.) Then `release-verify`, and `release-export -- <empty folder>`, each also frozen. Replaces `run-frozen-release.ts` / `run-refreshed-play.ts`. The `SEMIO_OFFLOAD=never`, `CARGO_BUILD_JOBS=1` and tool-override environment of the old scripts are not part of the tool; export them yourself if still wanted.
