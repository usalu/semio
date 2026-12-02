# History stock-face inspection

History S8 expects a stock inspection after selecting a face. The workpiece already recognized `stock.face.<u32>` but the inspector only recognized the exact stock ID. The inspector now shares the existing workpiece ownership rule in the Process3D kit and renders the stock fields without changing the selected target. A stock face must have a canonical ASCII decimal u32 suffix; foreign owners, empty or malformed suffixes, leading zeros and overflow are excluded.

The language-neutral `stock-face.json` fixture has 13 cases. The inspector integration law selects each target, using face granularity for face IDs, and checks whether the stock width field is rendered. The independent JavaScript BigInt oracle validates the same fixture using AJV and passed all 13 cases via `repo tools exec node -- <inspection tests>/stock-face-oracle.cjs`. This oracle does not execute Rust. The Rust law and product build have not been run because browser acceptance is active; run the `process3d_panels_inspection` integration target once resources are available.

The current browser cut predates the Rust edits. A fresh sealed source capture and rebuilt Process component are required to exercise the repair.

The separate cut8 diagnostic ran all 21 steps with zero console errors and failed only the stock Inspector assertion. It observed canonical `beam.face.1288`, active `beam`, face component 1288, the Inspector's empty state, and a successful clear. The unmodified inspector source in cut8 matched the live source before the repair.

An isolated native Rust program compiled the exact shared `workpiece_target` function and passed all 13 fixture IDs. The full Inspector integration law is still pending. The History fixture keeps its stock ID and clear assertions and now also validates the underlying canonical face selection.
