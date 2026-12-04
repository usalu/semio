# Draw Command Path Map (2026-12-04)

Root `ANY` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any`. Read-only trace, not measured.

## A) Color change
`dispatchProgramAction` (`🧰️framework/.../🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts:146,177`) → guest `editFill` (`ANY/✏️editor/🛂️manifest/🦀️.rs:324-331`, inspector `ANY/✏️editor/📌️panels/🔍️properties/🦀️.rs:239`) → bounded job (`ANY/✏️editor/🧾️bounded-commands/🦀️.rs:102`, 65,536 raw bytes, 1 unit/step) → `replace-layer-fill` → new revision → `ANY/✏️editor/🖥️play-app/🦀️.rs:179` reconcile → `ANY/🧬️schema/🎬️scene/🧵️mounted/🦀️.rs` spawns a full geometry job (plan rebuilt; path paint reused by key).

## B) Rectangle
`Canvas2dHost/👆️pointer-lane/🟦️.ts:61-86` (one send in flight) → `ANY/✏️editor/⚙️gesture-jobs/🦀️.rs:321` `resumable(8192, 32, 1, …)`. Wire pages feed one per step (`:86-96`), then validate (`:98-104`) and dispatch (`:109-155`). The owner clones the whole snapshot per event (`ANY/✏️editor/🖐️gesture-owners/🦀️.rs:161,259,271,275`). Pointer-down waits for mounted geometry (`:170-181`). Pointer-up commits, bumps the revision, triggers a full geometry rebuild.

## Top throttles
1. One unit per step: gesture contract `:321`, fuel-0 yield `:81`, `retained-command/🔄️full-operation/🦀️.rs:564` caps each step at `max_work_units_per_step`. Each pointer event costs 3+ guest steps.
2. Serial settle: `dispatchProgramAction:177` awaits `awaitOperationSettle` (`shell-core-state/🟦️.ts:505`) before the next send.
3. Full-document clones per gesture event: `gesture-owners:161,259,271`.
4. Non-geometric changes rebuild the scene plan: `play-app:179`, `mounted`.
5. Pointer-down blocks on geometry readiness: `gesture-owners:170-181,207`.
6. Hover at rest runs a point query on every move: `gesture-owners:244-256`.

Estimate: color change ≈ 3 guest steps + full plan rebuild scaling with document size; rectangle ≈ 8-12 steps down, ≈3 per move batch, plus release, commit and rebuild.
