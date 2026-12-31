# 🪜 Landings in two steps

Rule of the main session, 31 December 2026, 02:30: machines with a queue get a changed file long before a new one it imports. So new files that a program loads land first; the changed files land when every machine that receives has the new ones. Where a changed file needs a new name from another changed file, the giver must be everywhere before the asker; better still, a stage puts the new names into a new file, then two steps are enough.

Fill the column with `who-has.py --ask --stage <stage>` or `who-has.py --ask <path>…` (EVERY-WORKER-READY-AND-SELF-HEALING, by worker-readiness; run from the repo root): published records first, then one `read` per machine that is behind; exit 0 only when all have them. It takes only paths that are on live already. Not in it: machines without a fresh record (m01, m04, m05, m09, m12, m13, m19), and the hub.

`landing-steps.py <stage name>` in `☀️17/SATURATE…` (by lean-builds) orders the steps, also more than two, names that go, and circles. It also sees a new key that a changed program asks of a changed JSON file (the table first). It does not see a changed VALUE under an old key, nor a key built from parts; it names such pairs under `look`, and the author must say what holds. Answered so far: lane stage 1 (`📸️snapshot` and its schema): only a description is new, no order needed; any-machine-reads (`📐️policy` and its schema): no order needed, says its author.

The column "machines that lack them" is filled from the script of worker-readiness; "not asked yet" means just that.

| Stage | New files, first step | On live | Machines that lack them | Second step waits for |
|---|---|---|---|---|
| `a-repair-does-not-wait-for-every-file` | `🌐️remote-execution/🛰️sidecar/🚦️ready/🚑️early-repair/🟦️.ts`<br>`🌐️remote-execution/🛰️sidecar/🚦️ready/🚑️early-repair/🧬️schema/🔣️.json` | 02:12:56, changed file back to the old text 02:32:31 | **02:40:** g1-m03, g1-m15; 13 machines have them |   |
| `a-call-that-cannot-be-served-is-told-so` | `🌡️host-capacity/⛓️hold-and-wait/📖️texts/🔣️.json` | 02:21:44, changed files back to the old text about 02:30 | **02:40:** g1-m03, g1-m15; 13 machines have them | giver `⛓️hold-and-wait` before asker `🎫️gate` |
| `roles-say-their-memory` | `🌡️host-capacity/🛡️warden/🧩️fleet-roles/🧬️schema/🔣️.json` | 02:16:55, changed file back to the old text about 02:30 | **02:40:** g1-m03, g1-m15; 13 machines have them |   |
| `hub-keeps-its-tools-current` | `🌐️remote-execution/🛰️agent/🏛️upkeep/🟦️.ts` | 02:47:48 to 02:47:50, in the bundle | **02:52:** g1-m03, g1-m10 (8 files in its queue), g1-m15 (376); 12 machines have them | giver `🪢️pinned` before asker `👷️worker` (checkout-test) |
| `a-held-stage-keeps-the-retry-limit` | `🌐️remote-execution/🛰️sidecar/🚦️ready/🩹️degraded/🧬️schema/🔣️.json` | 02:47:48 to 02:47:50, in the bundle | **02:52:** g1-m03, g1-m10 (8 files in its queue), g1-m15 (376); 12 machines have them | a-repair whole (same file `🚦️ready/🟦️.ts`) |
| `snapshot-lanes-are-copied-in-portions` | `📸️snapshot/💓️beat/🟦️.ts`<br>`📸️snapshot/💓️beat/🧬️schema/🔣️.json` | 02:47:48 to 02:47:50, in the bundle | **02:52:** g1-m03, g1-m10 (8 files in its queue), g1-m15 (376); 12 machines have them | its tests; THREE steps: `📸️snapshot/📖️texts/🔣️.json` (key `wait.stalled`, asked by the new `💓️beat`) before `⏩️advance` and `🪟️copy` |
| `an-idle-lane-is-taken-over` | `📸️snapshot/🤝️takeover/🟦️.ts`<br>`📸️snapshot/🤝️takeover/🧬️schema/🔣️.json` | 02:47:48 to 02:47:50, in the bundle | **02:52:** g1-m03, g1-m10 (8 files in its queue), g1-m15 (376); 12 machines have them | lane stage 1 whole, its tests |
| `set-gate-3` | `🧩️change-group/🚦️gate/🏷️names/🟦️.ts`<br>`🧩️change-group/🚦️gate/📖️texts/🔣️.json`<br>`🧩️change-group/🚦️gate/🚪️release/🟦️.ts`<br>`🧩️change-group/🚦️gate/🛰️fleet/🟦️.ts`<br>`🧩️change-group/🚦️gate/🟦️.ts`<br>`🧩️change-group/🚦️gate/🧬️schema/🔣️.json` | 02:47:48 to 02:47:50, in the bundle | **02:52:** g1-m03, g1-m10 (8 files in its queue), g1-m15 (376); 12 machines have them | its 23 test files; THREE steps: `🧩️change-group/🧬️schema/🔣️.json` (keys `asked`, `verdict`) and the file that gives `arrivalImportersV1` (sixth argument) before `✍️change`, `🔌️adapters`, `🛡️guard` and `🧩️change-group/🟦️.ts`, which load the new gate files |
| `any-machine-reads-files-of-any-other` | `filesystem/🧷️steady-read/🟦️.ts`<br>`🛰️remote-operation/📥️read-files/🟦️.ts`<br>`🛰️remote-operation/📥️read-files/🔣️.json` | 02:47:48 to 02:47:50, in the bundle | **02:52:** g1-m03, g1-m10 (8 files in its queue), g1-m15 (376); 12 machines have them | its types, would-promote; no order inside the second step (its author, by reading) |
| `ready-is-asked-for-a-capability` | none | no | – | THREE steps of changed files: `🧮️plan-funding/🧬️schema/🔣️.json` (key `capability`), then `🧮️plan-funding/🟦️.ts` (name `planPeerReadyV1`), then `🏭️plan-producer/🟦️.ts` |

Type check of the bundle alone on live (02:45, TypeScript 7.0.2): 15 errors, 12 of them old, in live files compiled along; 3 in new files that expect their second step (`🚦️gate/🛰️fleet` 1, `💓️beat` 2). Nobody loads them until then; the three go with the second steps.

The bundle: `new-files-of-six-stages-stage`, sum db8d0f7e096321412d3c060759ba1871fbd268d152a930111e5c897a866a7e38, 15 files, nothing changed in it, no tests in it. Laid 02:38; it replaces `new-files-of-five-stages-stage` c7ac55c6….

## Files per step

By `landing-steps.py` at 02:4x, tests left out; run it again before each hand-over.

| Stage | Steps |
|---|---|
| `a-call-that-cannot-be-served-is-told-so` | 1, then 1, then 1 |
| `roles-say-their-memory` | 1, then 1 |
| `a-repair-does-not-wait-for-every-file` | 4, then 1 |
| `hub-keeps-its-tools-current` | 1, then 3, then 1 |
| `a-held-stage-keeps-the-retry-limit` | 1, then 4 |
| `a-worker-keeps-what-it-offered` | 2 |
| `ready-is-asked-for-a-capability` | 1, then 1, then 1 |
| `a-renewal-looks-again` | 3 |
| `set-gate-3` | 6, then 3, then 4 |
| `snapshot-lanes-are-copied-in-portions` | 2, then 3, then 2 |
| `an-idle-lane-is-taken-over` | 2, then 4, then 1 |
| `room-is-judged-at-the-units-size` | 6, then 2 |
| `gate-chain-ac-joined-CHECK-ONLY` | 1, then 7, then 1 |
| `a-service-grant-names-its-standing` | 3, then 6, then 1 |
| `any-machine-reads-files-of-any-other` | 3, then 1, then 4 |
| `the-light-front-is-the-only-way` | 8, then 4, then 2 |
| `new-files-of-six-stages` | 15 |

## Second steps, as bundles

Asked again every five minutes for all 19 files at once (`first-step-watch.sh`, log in `🗑️generated/first-step-watch.log`).

| Bundle | Files | Sum | State |
|---|---|---|---|
| `second-step-a-refusal-and-roles-stage` | `⛓️hold-and-wait/🟦️.ts` (refusal), `🛡️warden/🟦️.ts` (roles-say) | see the hand-over | waits for g1-m15 (g1-m03, g1-m10 have what it needs); types, tests beside the old gate and would-promote queued |
| `second-step-b-repair-stage` | `🚦️ready/🟦️.ts` (a-repair) | see the hand-over | waits for g1-m15 and g1-m03; its papers are those of a-repair 38cf23f4… |
| `third-step-of-the-refusal-stage` | `🎫️gate/🟦️.ts` | e5e811ef… | after the second is everywhere |

Why nobody may be overtaken: g1-m15's sync lays the NEWEST waiting file first, so a second step sent early would arrive before the new files.

Each step is tested on live as it will really stand, with the old text of all later steps beside it.

set-gate-3, by change-sets (by reading): `🧬️schema/🔣️.json` and `🛬️arrival/🏃️check/📜️script.ts` first; then `🧩️change-group/🟦️.ts`; last `🛡️guard`, `🔌️adapters`, `✍️change` and `🚉️land/⌨️command/🟦️.ts`. If `✍️change` came before `🧩️change-group/🟦️.ts`, a good release would be reported as not answered.

What the stragglers would load after the second step, as asked at 02:52:

- **g1-m03** (disk full, 380 waiting): has the refusal's texts and the roles' schema, so `hold-and-wait` and `warden` would load there. It LACKS the two `🚑️early-repair` files ("refused" there means missing, tried by worker-readiness at 02:58): with the new `🚦️ready/🟦️.ts` its readiness role would not start. It does receive: two files have come since 02:39.
- **g1-m15** (376 waiting): lacks all 19; each of the three changed files would fail to load there if it came before the new ones.
