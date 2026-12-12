# Lane FEM result (12/11 ~22:00)

## Done
- FEM 2D stale tests fixed (editor_app now compiles): `🧪️tests/🔬️unit/🦀️.rs:76` `CanvasPointerUp` gets `path: vec![]`; `🎭️modes/✏️edit/🪟️windows/🧱️model/🧪️tests/🔬️unit/🦀️.rs:58` `merge_carrier(.., payload.as_str())`.
- Root cause for the `host-route#capture-pending` flood: the 12/10 fix (ticket GET-FEM `fem-action-source-admission-2026-12-10.md`: chain bounded units inside one advance) is absent from the tree and HEAD (no `CAPTURE_UNITS_PER_TURN`/`TYPING_UNITS_PER_TURN`; made on another checkout and lost). Re-implemented both:
  - `🔌️plugin/📜️declaration/📨️emission/🛂️metadata/🔗️view/routing.rs`: `capture` now loops `capture_unit` (old body) up to 128 units while progress/work moves, not cancelled, not yielding.
  - `🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs`: `prepare_action_typing_before` same loop (128).
- Effect: selectAll route-capture advances 55 -> 1 (2D), total admission 76 -> 22 (2D), 85 -> 22 (3D).

## Verified by (ran)
- 2D `command_cost`: 6 pass / 8 fail (compiles; logs `🗑️generated/fem/2d1.log`, `2d2.log`). 3D `command_cost`: 4 pass / 5 fail (`3d1.log`).

## Not done (still red, not ceilings-raised)
- selectAll admission 22 advances vs ceiling 8 (3D) / 9 (2D): remaining are 1 capture + 3 typing-before advances (chain still stops after few units) and ~16 gate-less advances (typed-command drive). 12/10 doc also says the parser record must be retired in its own turn: not re-landed.
- addNode 84 host turns (ceiling 49) and setCamera 152 (95), 2D hover/pointerDown 104-105 (99), pick press bytes 581k (570k): dominated by one-unit-per-turn ladders in typed ingress (`typed-source#wire-catalog-record-pending`, `admit_wire` in `🎮️command/🎟️typed/🦀️.rs`, ~38+ INGRESS-TURNs) and `maintenance.store-replacement.quote`; same chaining idiom is the likely fix, not done.
- select 119 turns (25) and pick reserved job (93 reserved turns): not investigated (pick still routes through a worker job; one-shot shape not applied to select).
- Note: stray `DBGP closing=...` debug prints from a peer appear in test output.

INSTALL REQUEST (FEM): none needed for native tests; runtime code (routing.rs, actions) changed, include in next wasm/install.
