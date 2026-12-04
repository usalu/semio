ready to land: /Users/ueli/semio-wave-sp/1201/H480/stage - gate check pending (train); no ordering constraint (only touches bench router line, new modules otherwise)

# H480: edit-to-preview benchmark + rebuild fan-out report (worker feedback wave 10, row 8)

Stage: /Users/ueli/semio-wave-sp/1201/H480/stage (new modules under `📏️incremental/🏎️bench/`, one router edit).

## What it adds
- `repo bench preview --project <project:target> [--editor-file <f>] [--schema-file <f>] [--scenarios editor-only,shared-schema|all] [--runs n] [--lang en|de] [--json] [--file out.json]` (module `🔁️preview`): per scenario and run it writes a private stage (landing-tool stage format) with a scripted no-op edit (n trailing newlines for run n, so every run is a new input), runs `repo land proof <stage> -- repo run <project>` with `SEMIO_REPO_PROFILE=json`, reads the profile documents and attributes wall time to admission / compilation / linking / publication / test startup / other / uncovered (prefix table declared in the schema). Report: median and slowest cycle plus per phase median, time inside the slowest cycle and share. Progress per run, cancellation checked before each run and the child killed on abort. Live tree is only read.
- `repo bench fanout --crate <name> [--metadata <cargo-metadata.json>]` (module `🕸️fanout`): static reverse-closure from `cargo metadata` (normal+build edges; dev-only edges do not count): dependent crates with distance and own fan-in, relinked bin/cdylib targets, shared hubs (>= 8 transitive dependents or a name token value/store) listed first. Without `--metadata` it runs `repo cargo --store=shared --configuration=prototype -- metadata --format-version 1 --offline` (unproven on a real workspace).
- Router: `bench/⌨️command/🟦️.ts` dispatches `preview` and `fanout`.

## Proof (ran on the coordinator machine, nice 10, one process each, APFS clone overlay under /Users/ueli/semio-wave-sp/1201/H480/ov, no symlinks)
- `bun test` on both new test files: 14 pass / 0 fail (attribution table and fan-out equal the independent Python models in 🧪️tests/🐍️.py; fakes for spawn/files/clock; cancellation, failed run, live file untouched, per-run distinct edit, bilingual render, closed arguments).
- tsc (one process, nice 10, overlay clone, bun-types) over all new files + router: 0 errors in the stage files (other errors in the partial overlay are untouched files whose imports the clone lacks).

## Not done / dependencies
- `repo land proof` (H349) is not in the installed CLI yet (`repo land proof ...` is parsed as stage dir "proof"); `bench preview` needs it for the private overlay and will fail with that error until H349 lands. Never ran a real preview build.
- Not wired into the operations catalogue / help fixtures / `benchOptionNamesV1` (generated help + Rust parity make a hand edit risky): follow-up lane; option name tables are exported (`previewOptionNamesV1`, `fanOutOptionNamesV1`).
- Phase prefix table (linking/publication/test startup) is declared from naming conventions, not yet calibrated against real ledgers; unmatched rows land in `other`.
