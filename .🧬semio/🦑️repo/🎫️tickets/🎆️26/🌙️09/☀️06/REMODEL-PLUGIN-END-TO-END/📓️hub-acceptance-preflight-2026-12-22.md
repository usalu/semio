# Hub acceptance preflight, 2026-12-22

Scope: remodel two-person test (Hub `http://127.0.0.1:8787`, packages `stdio,stdio-text,gis,space,remodel`, one `3d.remodeling` document, editor, viewer, cold reopen). Source trace plus static checks. No Hub, no Rust or wasm build, no acceptance run.

## State

The three code blockers found by the first pass are fixed. The descriptor regeneration (step 1) is still required.

| Blocker | Fix |
| --- | --- |
| Serve has no `s` Home | New hosted playground `remodel-hub` (ports 6065/6165): `space` shell plus the `remodel` guest, closure exactly `space,remodel`. Declared in the remodel composition with `hosted_by = "space"`; entry in `✏️s/🧑‍💻dev/🎭️variants/🤝️hosted`. Any plugin can add the same row to its composition. |
| No accounts | `dev hub … --test-people` creates `user1@semio.dev` and `user2@semio.dev` before each Hub start, loopback only, password on stdin. Authored in `🌎️hub/🚀️local-bootstrap/👷️dev-owner/🧑️test-people`, shared with the runner. |
| `space` missing from the Hub | Add it to `--packages` (step 2). |
| `🧭️dev-route` fails under Bun | The source inventory loader is externalized in the remodel Vitest config, so the runtime imports its `blob:` module itself. |
| Stale remodel descriptor | open, step 1 |

`📤️document-transfer-tabs` (another agent's area) calls `createApp(appId)` without the Hub actor in Import Document, kept-file reopen and natural-file open (`🔶️scope/🟦️.tsx` lines 194, 513, 576). The two-person journey does not use these: it creates and opens through the Space, and the remodel imports are plugin actions on the existing instance. Kept files open with a local binding, so no actor applies. A Hub-bound document that is later opened through `🔸️open-document` gets its instance replaced by `reopenUnderHubActorV1`. No change needed for this run.

## Ordered commands for the final run

Run from the repository root. `R` is `repo`, or, where the installed launcher refuses,
`PATH="$(dirname $B):$PATH" SEMIO_WORKSPACE_ROOT="$PWD" SEMIO_UNIT_CACHE_REMOTE=off BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 "$B" "./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/📜️script.ts" repo` with `B` the managed Bun.

1. Regenerate the remodel descriptor from the final source (not executed):
   `R run workspace:components --configuration=release -- describe remodel --profile release`
   then `R run @semio-tech/s-dev-composition:generate` and `R run @semio-tech/s-dev-composition:verify-catalog`.
2. Start the Hub and keep it running (not executed):
   `R ./📜️script.ts dev hub http://127.0.0.1:8787 --packages stdio,stdio-text,gis,space,remodel --test-people`
   Wait for `test account ready` (twice) and `[dev-local-hub] ready at … admin capability in <dataRoot>/admin-capability.json`.
3. Build the web components of the session, `space` and `remodel` (not executed; no built `space` web module exists):
   `R run @semio-tech/framework-os-dev:prepare-remodel-hub-react-prototype`
4. Serve against the Hub (not executed):
   `S_HUB_URL=http://127.0.0.1:8787 R run @semio-tech/framework-os-dev:dev-remodel-hub-react-prototype`
   Take the origin from its `[dev] serving remodel-hub … at <origin>` line. The ticket watcher accepts that line.
5. Run the acceptance with a new short `--out` per attempt (not executed):
   `R run @semio-tech/remodel-js:browser-acceptance -- --hub http://127.0.0.1:8787 --serve <origin> --locale en --kinds 3d.remodeling --journey edit --admin-capability <dataRoot>/admin-capability.json --out "$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/a1"`

`repo run` graph planning is the main risk for steps 1 and 3 to 5: on 2026-12-22 `s-dev-composition:generate --exclude-dependencies` spent 34 minutes in "Reading the project graph slice" and failed (blocker `g1-m02-283`, confirmed). The catalog was generated instead by calling the registry's `renderCatalogFiles` and `publishCatalogFilesV1` directly.

## Type check

`tsc` 5.9.3 over the changed TypeScript files: one error, in `🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts` line 163, which this change does not touch. `repo typecheck` stayed idle for 9 minutes without output and was stopped.

## Tests

- `@semio-tech/remodel-js` Vitest: 1413 pass, 7 files, under Node 24 and under Bun 1.4.2
- hosted playground (`📇️registry/🧪️tests/🤝️hosted-playground`) and catalog composition, `bun test`: 48 pass
- generated projection (Vitest): 9 pass
- playground factory owners, `bun test`: 3 pass
- Hub birth argv (`🎫️hub.test.ts`): 5 pass
- test people: 3 pass
- two-human: opened 10, transport 6, head 3, retained roots 3, worker 1, node 6, edit witness 1, reconnect 1 pass; `🧩️opened/🧪️tests/🌐️browser.ts` fails 2 for lack of a parent Script invocation under plain `bun test`
- `🎮️playground-input-view` fails with `projectPlaygroundRegistryV1 is not defined` inside its evaluated source, before reaching anything changed here

## Not verified

Everything that needs a live Hub or the final component: no `os-hub` binary was found, so `credential set` was not run for real. Also unverified: the `remodel-hub` prepare and serve targets (graph planning), the `space` shell loading with only `remodel` next to it, sign-in, space creation and sharing, the creation catalog offering `3d.remodeling`, the edit witness, undo control, viewer role switch and cold reopen.
