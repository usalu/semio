# Planar waiting pins and live solver batches

Planar copy states now distinguish waiting, reserved and placed copies. A user can reserve a selected waiting copy, unpin it to resume automatic placement, and explicitly drag it into a target. A manual drop transfers the explicit waiting pin to the placement. The solver publishes exclusions in one batch per reservation change. A temporary drag can constrain the live candidate while the best layout still excludes the reserved copy. The selected-copy inspector and artifact tree show the translated reserved state.

Pin, drop, unplace and unpin use guarded, reversible copy-state events. The sparse copy delta compares only placements and waiting reservations, and inverse admission does not clone geometry or linear results. Part quantity and delete/create prune or restore reservations alongside placements in one guarded operation. The planar stock roster and the linear plan's authored element roster remain independently editable; linear result admission compares the authored linear curve, element identities and gap.

## Verified

- A standalone runner compiled the actual planar engine, geometry and foundation source. All nine tests from the planar unit module passed. The new regression covers invalid-batch refusal, exclusion precedence, current and best candidate removal, a transient manual drag, and restoration.
- The independent SQLite oracle passed eleven shared copy-state sequences and three stock quantity cases. The extracted actual quantity planner also passed prune, restore and stale peer guards. See [planar contract and stock](planar-waiting-reservation.md).
- Stable Rust parsing and third-party schema parsing ran on changed sources. Ajv accepted three valid live tick forms and rejected four malformed payloads. The linear scenario passed cancellation, retargeting and a 20,000-element solve; publication used a stand-in mutation codec. A native text, pack, and SQLite round-trip regression was added and awaits a runnable native editor build.

## Delivery gate

Two official planar editor tests stopped before compilation at the 8 GiB minimum. The fleet leaf test captured source but reported no idle machine. The standalone engine result does not cover the authoring crate, actual Store round trips, or mounted browser interactions. Fresh GitHub Pages staging remains pending.
