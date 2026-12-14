# React Effective Cargo Flags — 2026-12-13

Attempt `react-profile-fixed-3840-dec13` captured `5c1692592eccca3d8578b5fa73723a9ace9d6598c119a48bb6dd0aacb0331296`, including the registered Hub Sourcing profile owner and actor receipt facade. It crossed profile selection but exited 1 before component compilation because compiler ingress rejected `-Z share-generics=yes`. No ready or History receipt was produced.

The schema already admits that exact unstable option only for rustc on wasm32-wasip2. Ingress had called the unscoped flag checker without the selected target, despite the existing effective-flag helper. It now supplies the resolved Cargo target (cross-checked against the issued profile), matching selected target source, and explicit per-receiver environment override detection. The helper requires exact authored target flags and refuses scoped flags from overrides. All-source validation remains.

The focused law reproduced the missing ingress wiring first; after the repair it and the existing schema/SQLite suite passed 5 tests and 172 assertions, including native target, rustdoc, build-global and environment override refusals. Real ingress import and scoped source limits passed. A fresh managed compilation remains necessary.
