# Roles of the fleet program say their memory (stage `roles-say-their-memory-stage`, 30 December 2026)

Stage: `~/.local/share/semio/roles-say-their-memory-stage`, sum `5adcb0f5d11c26c4b12de884f1779046ca710d31ad0193a05029046c2fcb177f`, 5 files, **not landed**.

## `sidecars.json` is not changed

On every worker with a fresh record, `sidecars.json` has its keys sorted, which is how the native sync program (Rust: `🚀️slots/🦀️.rs` `health`, `🏃️daemon/🛟️supervise/🦀️.rs` `publish_health`) writes it; the TypeScript writer keeps insertion order. On the hub the parent of the roles is `…/entry/native/repo replica run`. A new field there needs Rust, so it was not done. The guard's record carries the roles instead.

## What changed (TypeScript and schema only)

`topWardenOthersV1` (`🛡️warden/🟦️.ts`): a process outside every subject belongs to the nearest role at or above it. Each role gets its own row, and a second one for children without a booking:

`{"pid":68567,"megabytes":170,"processes":1,"command":"role graph · own · footprint"}`

- Roles and the label are in the schema definition `FleetRoles`: replica (the sync program), build-agent, build-scheduler, build-cache, compile-health, graph, pool, ready, spool, fleet-power, fleet-host, fleet-mesh.
- `own` includes the role's launcher process. `resident` replaces `footprint` when one counted process could not be read as footprint.
- No new field, so readers that close the record accept it (`Other` is unchanged).
- No new measurement and no new process: the rows come from the table the guard already reads and charges each tick. So there is **no once-a-minute timer**, and no test for one.
- The other groups no longer count what a role row holds, so nothing is counted twice. The top 5 limit applies to the other groups only.
- Gone or unmeasured (0 KB): no row. A part below 1 MB: no row. A role that holds a booking itself: no row (it is a subject).
- Shown by the guard's own status lines, which already list `others`. `fleet status` does not show `others` and is unchanged. The label is made of identifiers; there is no new translated text.

## Hub figures (read only, `roles-memory-hub-figures.ts`, load about 54)

827 processes, 23 subjects, no role among the subjects.

| role | MB (footprint) | processes |
|---|---|---|
| replica | 2601 | 1 |
| build-cache | 477 | 2 |
| build-agent (own) | 359 | 2 |
| graph | 170 | 1 |
| ready | 170 | 1 |
| build-scheduler | 151 | 2 |
| pool | 117 | 1 |
| spool | 91 | 1 |
| fleet-mesh | 60 | 1 |
| fleet-power | 43 | 1 |
| fleet-host | 38 | 1 |
| compile-health | 30 | 1 |
| build-agent (children) | 1 | 1 |

Sum 4308 MB, of which the sync program itself is 2601 MB.

Cost per tick: building `others` took 1.39 ms (live code 0.17 ms), median of 41. One table read took 62 ms. `others` grew from 510 to 1673 characters. Live's `Mirror` check accepted the hub's state with the new rows.

## Tests

New: `🛡️warden/🧪️tests/🧩️fleet-roles` (vectors, Python oracle, 7 tests). Against live text: 0 pass, 7 fail, exit 1. On the stage: 7 pass, exit 0.

Warden tests, `🫙️holders`, `🛡️warden-hold` and the host-capacity status command test, one after another in mirrors under the write lock:

| | files | pass | fail | skip | files with exit 1 |
|---|---|---|---|---|---|
| live | 71 | 335 | 53 | 2 | 15 |
| stage | 72 | 344 | 55 | 2 | 15 |

The same 15 files are red on both, with the same failing test names. The count difference is the new file (7) and `📖️state-skew`, which sometimes ends without a summary and sometimes with 2 pass, 2 fail, on live and on the stage alike (run twice more on each). The causes of the live reds were not examined; the write lock refuses to start `ps`, which may explain some.

## Rollout

- 2 of 5 files are in the tools: every worker rebuilds, and the guard hands over to the new code.
- `others` gets longer (18 rows on the hub): the guard's hazard and "helpless" notices get longer, and a refusal or a tool-setup hold may now name a role. The one large `boot.sh run` group shrinks to what is no role.
- Other stages change the same two files (`a-booking-names-its-limit-stage`, `warden-names-unbooked-stage`, and others): whoever lands second rebases. No merge was tried.

## Not run

Type check, builds, `repo stage`, any other host-capacity test, the Rust readers of `memory.json`, Linux and Windows (their "resident" case is covered by vectors only).

## 31 December, 01:24: the role list has a file of its own

Sum now `9891037c79e66be58e95d0af7801d7bfc96be337994024c7cf804e0dad97059f`, 5 files; `8224b5d9…` is void.

- **Why:** the list stood in `🛡️warden/🧬️schema/🔣️.json`, which native programs embed (`🎫️gate/📖️status/🦀️.rs:15`, `🎫️gate/🚪️selection/policy.rs:9`, `🔌️mcp/🔨️build-runner/pressure_history.rs:6`). Landing it would have made every worker judge its native `repo` out of date while native is held.
- **Now:** `🛡️warden/🧩️fleet-roles/🧬️schema/🔣️.json`, read by TypeScript only. The embedded schema stays as on live. `stage-reach.py`: clean.
- **Measured (mirror):** own test 7 of 7. The warden's main test has 15 red cases, the same 15 names on live's text in the same mirror.
- **Owed with the next native round:** the new file belongs in the list `Sources` of the warden's schema, by which a running warden notices new code. Until then a later change of the role list ALONE does not restart a running warden. This landing does, since it changes `🟦️.ts`, which is on the list. The description of `Other` in that schema should then also name the role rows.
- **Not run on the new sum:** types, would-promote, official run (both queued runs take the stage's text at their turn).
