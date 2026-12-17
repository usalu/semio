# Retired fleet workers: sweep, rebaseline, lift (2026-12-17, g1-server)

## What was built (gate version 21)
- New mesh gate verbs `listing` and `sweep-lost` (closed verb set, arguments `none`, JSON on stdin), companion `🧺️lost/🟨️.mjs` (+ `.d.mts`) in the mesh sidecar; `Policy.lost` in the schema (limits, protected roots `.git` and `.cache`, stamp form), `Verb` enum, `Messages` `lost.listed` and `lost.swept` (EN/DE), `gateVersion` 20 -> 21 in program and schema, verb lists of the CLI surface/help/fixtures extended.
- `listing`: children of named directories (name, kind, bytes, mtime), one level per call, never follows links, bounded (`maximumDirectories`, `maximumListedEntries`, `maximumDirectoryEntries`), resumable through `rest`. It carries no ignore rules; the coordinator walks level by level and applies the real replica rules (`compileIgnoreV1` + `sharedV1`).
- `sweep-lost`: moves named files/links under `.cache/f/lost/<stamp>/<path>`; refuses `..`, absolute, backslash, over-long, `.git`/`.cache` roots, paths below a link, directories; skips a file whose size/mtime differs from the listing row (`changed`).
- Tests: `🧺️lost/🧪️tests/🟦️.ts` (7 pass), language-agnostic vectors `🧫️fixtures/🔣️.json`, Python oracle (`posixpath`, `shutil`), gate verdict vectors for both verbs in the mesh fixture; mesh `🧪️tests/🟦️.ts` 47 pass.
- Rollout: sealed with `emergency-gate-seal.mjs`, pushed with `emergency-gate-push.mjs` (adopt) to m01, m02, m08, m13, m10, m11, m16, m18, m06 (refreshed in place, no daemon restart). m04 (Linux) adopt ends `install: exit 1`, gate stays at the old version.
- Coordinator scripts (this folder): `mesh-call.mjs` (one verb with JSON stdin), `sweep-plan.ts` (`<origin> plan|sweep`; env `SWEEP_OUT` for output, `SWEEP_DIFF=1` also sweeps content-differing files), `sweep-many.sh`, `unpark-lift-gate.ts`, `rebaseline-order.ts`, lift with `../☀️08/CLEAR-WORKFLEET-BLOCKERS/sw-retire.ts <o> undo`.

## Unparking m11, m16
`parked.json` of both said "unpark only through the protocol 4 lift gate": `unparkV1` (`🅿️park/🟦️.ts`, `mayReturnToActiveV1`) lifts when the origin advertises protocol >= 4. Both advertise 4; `unpark-lift-gate.ts g1-m11 g1-m16` returned `resumed: true`.

## Mesh restart (stale-entry)
`restart-mesh` is a fix on the machine itself (its sidecar); the gate has no verb for it, and `restart-replica` would bounce a live daemon. m12, m18, m20 answer `ping` through the gate (only their roster entries are stale); m05 times out (192.168.178.65:22977), so it is offline. Not applied for m20 (live worker) and m12 (permission prompt). m18 was bounced by its rebaseline anyway.

## Findings
1. Local-only files: found and swept as planned (m01 91, m02 294, m08 453 of 457, m13 72 of 74, m10 390 of 392, m11 124 of 127, m18 139). Workers have live agents writing files; `changed` ones stay.
2. A sweep after the rebaseline is wrong: the coordinator tree lags the fleet, so recently published fleet files look local-only (m02 second pass moved 111 such files; a second rebaseline of m02 restored them). Sweep only before the rebaseline, with a coordinator tree scanned minutes before.
3. The receive-only rebaseline of the installed daemon does not restore all content-differing files: m02 held 382 and m13 460 files whose size differs from the head (old `exec/🦀️.rs` 20159 vs 20493 bytes, `Cargo.lock` files). Sweeping them (`SWEEP_DIFF=1`) and rebaselining again did restore them (m02 `Cargo.lock` back after the second rebaseline).
4. `Cargo.lock` files differ on every worker (m02 2861715, m03 2848425, m08 2848512, m10 2861715, m13 2848177 bytes): builds rewrite them. Any differing put by a probation origin retires it again, so a worker that builds during its 60 minutes breaches regardless of the sweep. The probation rule needs a source decision (e.g. `Cargo.lock` of build output, or drop-without-retire).
5. m01: after the rebaseline order its daemon never reached `sync true` in about 70 minutes (publish ground `unsealed`, load 8, incoming 0-60); still retired.
6. m16 was lifted without a sweep (its sweep output was lost when another process removed the ticket `🗑️generated` folder); watch it.

## Per worker (state at about 11:40 CET)
| worker | swept | lift | outcome |
|---|---|---|---|
| g1-m01 | 91 | not lifted | rebaselined, never synced; retired |
| g1-m02 | 294 + 111 (wrongly) + 389 content | lifted 10:38 (probation) | re-retired by g1-m07 at 11:03 (`exec/🦀️.rs` differs, stale content); diff sweep + rebaseline, lifted again, on probation |
| g1-m08 | 453 | lifted 10:54 | re-retired by g1-m03 about 11:25 (`✏️s/🔌️plugins/✒️writer/🏭️bridge/Cargo.lock`), now armed `autoLift` |
| g1-m13 | 72, then 30 + 460 content | lifted 10:54 | re-retired by g1-m17 (`🌎️hub/Cargo.lock`); swept again, rebaseline restarted its daemon, retired |
| g1-m10 | 390 | lifted 10:57 | re-retired by g1-m03 (`✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.lock` differs), armed `autoLift` |
| g1-m11 | 124 (unparked) | lifted 11:08 | on probation, no breach so far |
| g1-m16 | none | lifted 10:56 (unparked) | on probation, no breach so far |
| g1-m18 | 139 | not lifted | daemon dead (boot loop exit 75), attest 2 h old; retired |
| g1-m04 | not possible | no | Linux, its worktree code does not start (missing export `nativeDirectoryRefreshAgeV1`), gate stays old; needs an operator |
| g1-m06 | gate pushed | no | still catching up (89k incoming, no publish level) |
| g1-m05, m09, m12, m19 | skipped | no | m05 offline; m09, m19 offline hardware; m12 permission prompt |

`repo fleet why-not-ready` names retirement for m01, m13, m18, m04, m06 and probation for the lifted ones.
