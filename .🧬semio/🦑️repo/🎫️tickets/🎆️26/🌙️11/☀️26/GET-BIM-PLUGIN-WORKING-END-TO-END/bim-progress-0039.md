# BIM Acceptance Custody and Cold Inference

## Browser acceptance

The acceptance runner checks its abort signal at each child launch, before creating the child log or spawning. This closes the window where a prior child could exit successfully after cancellation and the verification oracle could still start. The runner and authenticated handoff suite passed 26 tests in `20261211T003710690Z-83178-hu5xr6`. The new regression first failed against the earlier runner in `20261211T003658161Z-82925-6iupex`. The real browser and publisher did not start.

The exact 5f47 product cut has an overlapping replacement hold, registered in `20261211T003750002Z-83840-i5hz7n` with child PID 83847, through 02:07:50 UTC. The preflight default was updated only after both source holders passed checks against their running managed receipts, child PIDs and custody entries. The old owner was then retired and recorded a clean exit and source release. The four no-launch preflight unit tests passed in `20261211T003838945Z-84541-aduxjw`.

The complete advisory preflight `20261211T003859822Z-84818-54gi70` verified the live replacement holder, b915 frontend, its 15c6 source and actual projection child, and an available publisher owner slot. It denied both a fresh snapshot smoke and the publisher under memory warning. It observed minus 830 MiB ordinary headroom, 1,283 MiB reachable, no waiters, and the installer and interactive Stdio grants. Rust had about 15.29 GiB free and still has no verified compatible exact warm lane. The most recent swap sample was 1,083 MiB. No heavy action was submitted.

## Cold IFC and BCF

The current full BIM model graph implements `InferredField`. The model graph session's ostensibly funded `step` checks the caller and computes a fuel ceiling, then calls `step_cold` and charges after it returns. The active parity patch does not change this session or the inference engine. The incomplete BCF driving draft also leaves the session unchanged. Simply adding cursor retirement to that draft cannot establish bounded original-owned inference during the active work and would leave the cold code's native allocations outside the intended retirement contract.

The value framework has typed adapters for the track's `HashMap`, `HashSet`, and `Vec`, and BIM's ModelNode and ModelValue already derive `RetireOwned`. Link and the touched paths wrapper still need an ownership proof, and the existing standard `BTreeMap` adapter explicitly leaves the backing nodes unpriced while `pop_first` can release them. The scoped next implementation needs a budgeted projection producer with accounted storage, with typed retirement from the first allocation. The independent Original storey projection already uses `InferenceValues` and a close ladder, demonstrating a pattern, while House requires further geometry. No change was made to the production runtime or to the writer's selection semantics in this pass.

Evidence: repo runs `20261211T003139849Z-78634-s1m93j`, `20261211T003713297Z-83243-er350h`, `20261211T003719908Z-83335-b6e0o5`, `20261211T003730314Z-83490-k6pp04`, and `20261211T003832300Z-84439-h3ffwu`.

The real test gates still include all six browser export isolations, Office and edited Demo, matching emitted IFC and BCF identities, the registered Stdio file worker, and the native House Storeys, Plan, World, close and reopen interaction.
