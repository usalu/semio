# Curve rejected drag copies

Staged placement used to clone the entire Curve plan before checking whether the pointer was within the allowed target distance or whether the requested element existed. It now scans the original curve and confirms the element before cloning. Invalid vertex identifiers are also checked before cloning. Valid drags retain the same full geometry validation and guarded source handling.

The extracted real Rust drag probe passed using the existing shared staged and target-drag fixtures. Its instrumented plan clone asserts zero copies for an out-of-tolerance staged placement and an out-of-range vertex; it also exercises valid target movement and frozen preview picking. SQLite independently checks the fixture's staged projection and frozen drag distance. The probe substitutes the surrounding UI and snapshot types and does not establish hosted browser behavior.
