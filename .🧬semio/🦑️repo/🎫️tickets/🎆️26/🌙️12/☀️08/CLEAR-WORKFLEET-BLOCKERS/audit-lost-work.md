# 🔎️ Lost-work audit (lane LST)

Scope: markdown notes under 🌙️12 for ☀️09 and ☀️10. ☀️11 does not exist under 🌙️12. Read-only audit; no git mutations.
Tree = working tree under `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/`. HEAD = `git cat-file`/`git grep` against HEAD.

## Scope notes
- ☀️09 `REPAIR-*/first-errors.md` (about 90 files) are compiler error dumps with no landed-change claims. Skipped.
- `fem-inline-one-shot-2026-12-10.md` and `fem-action-source-admission-2026-12-10.md` are NOT under 🌙️12. They sit under 🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END. Not audited here.
- No ☀️11 notes exist under 🌙️12.

## ABSENT / PARTIAL first

| Claim (note) | Named item | Status | Evidence |
|---|---|---|---|
| DRAIN-PACKED, findings | fixture `🧪️tests/🧫️fixtures/🪨️loose-drain.json` | PARTIAL | Not at the claimed path. Matches exist elsewhere (5 in tree, 4 in HEAD). Note path wrong, content present. |
| DRAIN-PACKED, findings | `witness-probe.ts` | ABSENT (by design) | Ticket-folder probe, not a repo file. No hit in tree or HEAD. |
| FLEET-SSH-MESH, result-mesh | `Child.on_retired` | PARTIAL | Real field is `spec.on_retired` at `🔁️replica/🧷️sidecars/🚀️slots/🦀️.rs:297`. Present in tree and HEAD. |

## PRESENT (tree and HEAD)

| # | Note | Claimed item | Status | Evidence |
|---|---|---|---|---|
| 1 | BOUND-FSEVENTSD findings | `EVENT_DAEMON_POLICY_V1`, `eventDaemonGenerationV1` | PRESENT | `🎣️tiers/🟦️.ts:396,402`; HEAD yes |
| 2 | BOUND-FSEVENTSD findings | `eventDaemonStepV1` | PRESENT | `🎣️tiers/` and `🔁️replica/🟦️.ts`; 5 hits in tree and HEAD |
| 3 | BOUND-FSEVENTSD findings | `daemonProbe` in replica | PRESENT | `🔁️replica/🟦️.ts:3866`, heartbeat at `:3898` |
| 4 | BOUND-FSEVENTSD findings | `EVENT_DAEMON_POLICY_V1` import in replica | PRESENT | `🔁️replica/🟦️.ts` (listed by rg) |
| 5 | DRAIN-PACKED findings | `writeTreeV1` (archivist, kept) | PRESENT | `🌿️git/🟦️.ts:205`; `🌿️git/🟦️.ts:213` has the observed-dir variant comment |
| 6 | DRAIN-PACKED findings | `rescueLocalPacksV1` | PRESENT | `🔁️replica/🧷️packgate/🟦️.ts:160`, called at `🔁️replica/🟦️.ts:3641` |
| 7 | DRAIN-PACKED findings | `healGitPathV1` (heal sweep) | PRESENT | `🔁️replica/🟦️.ts:2626` |
| 8 | DRAIN-PACKED findings | `heal_one` (Rust) | PRESENT | `🔁️replica/⚙️engine/🌿️stage/🦀️.rs` |
| 9 | DRAIN-PACKED findings | `LoosePackPolicy` (consolidate) | PRESENT | `🔁️replica/🧱️consolidate/🟦️.ts` plus schema |
| 10 | DRAIN-PACKED findings | `🪨️loose/🟦️.ts` and `🪨️loose/🦀️.rs` | PRESENT | both exist in tree and HEAD (under `🧷️packgate/`) |
| 11 | DRAIN-PACKED findings | `🔁️replica/🧪️tests/🪨️loose-drain.ts` | PRESENT | exists in tree and HEAD |
| 12 | FLEET-SSH-MESH result-mesh | `🔁️replica/🧷️sidecars/🕸️mesh/` (`🟨️.mjs`, `🦀️.rs`, schema) | PRESENT | all exist in tree and HEAD |
| 13 | FLEET-SSH-MESH result-mesh | `meshServeReportV1`, `serviceTail` | PRESENT | `🕸️mesh/🟨️.mjs:387,391` |
| 14 | FLEET-SSH-MESH result-mesh | `code_sidecar_scripts`, `module_sources` (Rust) | PRESENT | `🩺️attest/🧬️code/🦀️.rs` |
| 15 | FLEET-SSH-MESH result-mesh | `codeSidecarScriptsV1`, `moduleSourcesV1` (TS) | PRESENT | 1 and 7 hits in tree and HEAD |
| 16 | FLEET-SSH-MESH result-mesh | `MeshState` | PRESENT | 3 hits in tree and HEAD |
| 17 | FLEET-SSH-MESH result-mesh | `sidecars.tick(...)` retired gate | PRESENT | 2 hits in tree and HEAD |
| 18 | FLEET-SSH-MESH result-mesh | `retired_now` (native daemon) | PRESENT | `🔁️replica/🏃️daemon/🦀️.rs:74,241` |
| 19 | FLEET-SSH-MESH result-mesh | `mesh.sh` writes `service.log` | PRESENT | `mesh.sh` and `service.log` hits in tree and HEAD |
| 20 | FLEET-SSH-MESH result-mesh | `🔁️replica/🧷️sidecars/🦀️.rs`, `🧪️tests/🦀️.rs` (retired wiring) | PRESENT | `on_retired` hits in tree and HEAD |

## Not audited (out of scope or not code claims)
- SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY design/requests/brief: staffage identifiers (`measureSuitability`, `depictDrawing`, `defaultDepictionOptions`) are PRESENT in `🎓️teaching/🏛️architecture/🧍️staffage/` (tree). Not checked against HEAD.
- CREATE-LARGE-LANGUAGE-MODELS-FINGER-BUNG-ASSIGNMENT: LaTeX and layout notes, not code claims.
- GET-LAYOUT-PLUGIN continuation.md: pointer only, no claims.
- REPAIR-*/📌️important notes: not individually audited.

## Summary
No ABSENT code claims in the ☀️09/☀️10 notes. The only gaps are path and name drift (PARTIAL, three items). The lost 12-10 fem notes are outside this scope. Their named fixes still need a targeted check.
