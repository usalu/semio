# Fleet remote probe, round 7

## 1. `--on` for `fleet run test-file`

Reproduced on g1-server (installed `repo`):

| Spelling | Result |
| --- | --- |
| `repo fleet run --on g1-m03 test-file <path>` | Parsed, accepted. Ends in the fault `worker-checkout-unavailable` ("no ready checkout candidate for g1-m03"). |
| `repo fleet run test-file <path> --on g1-m03` | Same, the option may stand on either side. |
| MCP `fleet_run_test_file {worker:"g1-m03", paths:[...]}` | Same fault. The tool argument is `worker`, not `on`. |
| `repo test-file --on g1-m03 <path>` | `Unknown option for test-file: --on=g1-m03`. This is the spelling peers tried: the local command has no `--on`. |
| `repo fleet test-file ...` | Unknown subcommand. |
| `repo fleet run --on g1-m03 test-file --dry-run <path>` | `error.syntax` usage refusal: the remote test-file declares only `--json --bail --level` and paths; `--dry-run` belongs to the local command. |

Findings:
- The parser (`remote-operation/⌨️command/🟦️.ts`, `🚩️controls/🔣️.json`: `target -> --on`) is correct. The target is chosen with `--on <origin|any>` of `repo fleet run` only.
- The same fault appears for g1-m10 and g1-m13, and `--on any` is declined with `no-idle-machine` on every worker: this is a coordinator-side placement fault, not a parse problem. Cause not proven (see blocker `g1-server-1111`): `why-not-ready g1-m03` says ready, `fleet status --section hosts` says free, `mesh call g1-m03 status` answers.

Changes:
- Help (en+de) in `⚙️operations/🔣️catalog.json`: `--on` flag text explains origin id vs `any`, that only `fleet run` takes it, that local `test-file` has none (use `--remote-only`); `fleet run` summary states `--on` is required and may stand before or after the operation; examples `repo fleet run --on g1-m03 test-file ...` on `fleet` and on `test-file`. Both compact runtime forms and the help snapshot fixture regenerated (`help-snapshot-regenerate.ts` in this folder).
- The named-worker fault now always carries a reason: when neither the setup observation nor the refusal list gives one, `why.named-silent` (en+de, `remote-operation/🧬️schema/🔣️.json`) names the setup observation and the two commands to read the worker (`client/🟦️.ts`, `namedWhy`).

## 2. `repo fleet mesh call` with a request payload

Cause: the gate verbs `listing`, `read` and `sweep-lost` read one JSON object from stdin, but neither the TS command (stdin `ignore`) nor `mesh.mjs call` (stdin only for `adopt`) carried it.

Design (schema-first): the mesh policy verb rows `listing`, `sweep-lost`, `read` gain `"input": "json"`. Then:
- `repo fleet mesh call <origin> <verb> --input=<json>` or `--input=-` (take it from the stdin of the command). Refused before anything spawns (en+de) for a verb without input, a non-object, or more than `Policy.lost.maximumInputBytes`.
- The runner writes the body to the stdin of the launch script; `mesh.mjs call` reads its stdin (bounded, validated JSON) and streams it into the ssh session to the gate.
- MCP `fleet_mesh` gets an `input` argument (flag `--input` in the catalogue and in the build surface policy).
- Verified live from this machine with the source `mesh.mjs`: `echo '{"dirs":[""]}' | node mesh.mjs call g1-m03 listing` lists the worktree root of g1-m03. `.cache` is a protected root of the gate (`listing` answers `error: protected`, `read` ignores `.cache`), so worker readiness files cannot be read this way; listed in the blocker.

The installed `repo` only gets `--input` after the next install; until then use `node <mesh.mjs> call <origin> listing|read < request.json` with `SEMIO_FLEET_MESH_DIR` set to the mesh directory.

## Files changed

- `🕸️mesh/🟨️.mjs` (sidecar gate client `call`), `🕸️mesh/🧬️schema/🔣️.json` (verb input rows)
- `fleet-status/🕸️mesh/🟦️.ts`, `⌨️command/🟦️.ts`, `🧬️schema/🔣️.json`, `🧪️tests/🟦️.ts`, `🧪️tests/🔣️.json`
- `⚙️operations/🔣️catalog.json`, `🗜️runtime/🔣️.json`, `📖️help/🗜️runtime/🔣️.json`, `🧪️tests/🧫️fixtures/📖️help/🔣️.json`, `🧪️tests/🧫️fixtures/🧭️scoping/🔣️.json`
- `🔌️mcp/🖼️assets/🏗️build-surface.json`, `🔌️mcp/🧪️tests/🧫️fixtures/🏗️build-surface.json`
- `remote-operation/🔌️client/🟦️.ts`, `remote-operation/🧬️schema/🔣️.json`

## Tests

- mesh command tests: 16 pass (new: input fixtures, input refusal, input reaches the runner, real runner pipes stdin).
- operations tests: 23 pass (help snapshots, scoping).
- Not run: the Rust golden of the MCP build surface (new case `fleet-mesh-call-input`, argv order assumed `--json` then `--input=`), `repo typecheck` (sealed snapshot unavailable while the tree changes).
- Unrelated failures seen, from concurrent edits by others: remote-operation tests (`fallback.variable` missing in the policy, headroom 6144 vs 12288, `not-ready` vs `worker-checkout-unavailable`), sidecar `end-orphans` test.

Blocker filed: `g1-server-1111`.
