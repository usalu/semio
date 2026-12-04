# Graph Service Startup Failure (R34)

## Evidence

The client message "ended without an exit record ... [log: [script] build:implementation-source ... | Internal er" hides the real error: the retry notice cut the whole line at 300 characters and the loss explanation alone used about 270 of them.

The service log is `<TMPDIR>/semio-repo/<uid>/host-<tag>.log` (see `hostEndpointsV1`). The log of tag `9ec6502caa65`, four direct starts at 20:57:47 to 20:58:30 on 2026-12-04, ends each start with:

`Internal error: undefined is not an object (evaluating 'schema.definitions.ReusePolicy.const') (reference acd13272)`

## Root cause

1. `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts` (modified 20:51) reads `schema.definitions.ReusePolicy.const` at module load. The schema `🧬️schema/🔣️.json` only gained `ReusePolicy` at 20:59.
2. In the shared worktree the module landed before its schema, so every service started in that window crashed while "Reading the sources of the build implementation" (`build:implementation-source`), before an exit row or cgroup existed. The failure was a transient landing-order race, now resolved: the schema has `ReusePolicy.const`, and `schema-contract.test.ts` pins it.
3. The "still working after 3835 s" line is a different symptom (a long `source.inventory.imports` read); the `semio_framework_diagnostic` Rust error in the same log belongs to the artifact build, not the graph service.
4. Independent defect that hid the cause: the lost-start notice in `🚪️client/🛰️plan/🟨️.mjs` truncated explanation and log tail together to 300 characters.

## Fix

- `lostCauseV1` gives the explanation and the service log tail separate budgets (`Diagnostic.lostExplanationCharacters` = 300 in the schema, log tail stays `lostTailCharacters` = 600), so the error line the log ends with always reaches the notice.

## Files changed

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/🛰️plan/🟨️.mjs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/🛰️plan/🧬️schema/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🔁️lost-start/🟦️.ts` (new test: the notice keeps the service's `Internal error` line in both languages, and a 2000-character explanation does not cut it)

## Verification

- `bun test ./🧪️tests/🔁️lost-start/🟦️.ts`: 4 pass, 0 fail.
- `repo show projects` now starts the graph service and loads all sources (no `Internal error`); it refuses by design, "this machine holds no sealed generation of the whole workspace ... Ask about one project (repo show project <name>)". Log: `🗑️generated/show-projects-1.log`.
- `repo show project os-hub`: see `🗑️generated/show-project-os-hub.log` (it waited for host capacity on a 16 GB machine under load).
