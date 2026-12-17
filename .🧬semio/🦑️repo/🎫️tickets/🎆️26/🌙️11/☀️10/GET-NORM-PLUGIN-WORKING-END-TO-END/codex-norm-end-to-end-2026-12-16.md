# Norm End-to-End Verification

## Verified

- The full action-wire, generated TypeScript twin and projection sweep passed 12,319 tests with zero failures. Run `20261216T125924352Z-2193-b8uq3b`.
- Play release acceptance routing and provenance passed 51 tests. The 60 hosted Norm cases were skipped because the release cohort was absent. Run `20261216T123250036Z-66485-u2ohc2`. A separate real headless Chrome run exercised the Play fixture through the mapped CDN routes. Run `20261216T123450555Z-69916-bl8wdh`. See [Play integration](codex-play-norms-integration-2026-12-16.md).
- The mutation-leaf taxonomy checker matched all 2,812 source leaves and passed strict schema validation and uniqueness checks. Run `20261216T142539207Z-96189-lqu677`. The TypeScript check of the final taxonomy extractor and source tests also passed. Run `20261216T142746925Z-98227-g9e32g`. See [taxonomy authority and Python consumer](mutation-taxonomy-model.md).
- DIN V 18599 validation against its independent SQLite oracle passed all 64 cases. Run `20261216T124441653Z-83758-mpmh50`.
- The installed native repo CLI classified offline lock regeneration as a 512 MB resolver operation. Five workspace resolutions completed through that CLI, and strict limits passed across the affected workspace manifests. See [workspace resolution](codex-release-workspace-resolution-2026-12-16.md) and [resolver admission](cargo-lock-resolution-capacity-2026-12-16.md).
- The command-boundary entity position fixture exercises valid unsigned 32-bit integers and malformed values with serde_json as the independent oracle. The Rust execution remains unverified while capacity is in use.

## Release gate

The hosted Play gate requires a freshly emitted Norm descriptor set, publication of the exact Play release cohort, and a pass for all 60 hosted routes against that cohort. The five-component descriptor run is `20261216T140801352Z-79333-0e4mar`.

The supported component entry point shares the repository graph service with other commands. The alternative current-graph request reached that same service and was cancelled. A Play TypeScript probe identified five generated framework outputs that its owner targets would refresh. I cancelled that probe to give the descriptor build precedence; the Play routing tests above passed independently.

After an alternate graph generation reported zero in-flight requests, the stop command drained both local generations and timed out. The original client stayed alive and tried to reconnect. Its pinned service identity was `b05ffaf…` at `h-e0af7fa9e2df.sock`, while the launchd replacement registered `3f33fcc…` at `h-a7480f3b7515.sock`. I cancelled the client after 120 seconds of waiting and started a fresh scoped descriptor run `20261216T143624533Z-7523-8shsb0` with native detached startup and fleet graph reads disabled.

The workspace-only Cargo resolver preserved all registry pins for DIN 16798 and EN 1998. ISO 16757 retains every existing registry pin and adds only `base64 0.22.1`. The s and Hub workspaces also preserve every registry pin. The final strict guard passed, with zero findings across all six manifests.

The pinned restart defect was reproduced and repaired. The focused run passed 24 cases, including an independently verified simulated launchd handoff. See [sealed graph restart](graph-service-sealed-restart.md). A new promoted snapshot `69b9c7fe010b` contains the repaired spawner. The descriptor run `20261216T144303068Z-13417-s59gk0` retained the earlier door `366567a62ee1` while the repository promoted `69b9c7fe010b`. Its graph service registered under the requested earlier identity. The later generation also registered under its own distinct launchd label. The descriptor run entered graph inventory and recorded more than 145,000 distinct source observations. The focused app-surface position test is also compiling through native `repo test-rust`.
