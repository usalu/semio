# WFC2D v1 source wiring

The held `be2b82af4697` manifest lacks three direct dependencies used by its V1 mirror: `semio-s-artifact-wfc-2d-authoring-mutations`, `semio-s-artifact-wfc-2d-fill` and `semio-s-artifact-wfc-2d-io` (`20261228T185344006Z-28154-adr6fg`). The compiler output directly reports all three unresolved crate names; the errors against `io::exchange` follow the absent IO owner (`20261228T185350565Z-28670-cong0w`).

The assigned manifest owner added direct paths to the actual authored packages, preserving the existing mirror. Its SHA-256 after this change is `499be75eb473834ccbc7c3014f7ebb3df2aff3aab13fcbb40f283b92a0bf6cd3`. The real IO package mounts `🚪️io/🦀️.rs`, which declares the full `🔀️exchange/🦀️.rs` implementation; V1’s existing mirror reexports that module rather than replacing it. The exchange retains all seven export formats and all three import extensions.

Ticket fixture `wfc2d-v1-wiring.json` and the independent SQLite-backed path/format check passed `20261228T185321315Z-26401-7fhuei`; this validates declared package identities, source routing and format arrays, not compiled or runtime behavior. The existing Rust exchange suite uses a neutral board fixture and third-party SVG, PNG, PDF, DXF and JSON readers. It was not run, and no second compiler was started.
