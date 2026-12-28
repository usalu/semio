# Descriptor route follow-up

Read-only follow-up on 2026-12-26. No ongoing job was restarted and no descriptor was emitted.

The supported writer remains `repo components describe <plugin-id…> --profile release`. Its release implementation accepts an explicit set, plans that set, builds and describes the freshly linked bytes, and writes the paired descriptors. The implementation checks that the requested profile matches the actual workspace build mode. Therefore an individual or small batch of the 13 IDs is a supported smaller build selection, but it does not bypass the native front's workspace graph planning. Prototype results cannot stand in for release results. The `--snapshot-sources` option can bind inputs to a snapshot; it is not a graph bypass. These are source observations, not a successful fresh run.

The only stdio-named Wasm files found beneath the local `.cache` are browser prototype core modules for stdio and stdio-office dated December 23–24, and an xlsx prototype component dated December 25. None establishes current release bytes for the 13 requested components. The scan was scoped to `.cache`, so it is not proof that no other managed artifact exists. No current release artifact or smaller graph-free publication route was established.

Sources: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts` lines 495–507 and `🧩️driver-stages/📸️plan/🧭️closure/🟦️.ts` (`componentsDescribePlanV1`); see also `descriptor-route-audit.md` and `release-pair-audit.md`.
