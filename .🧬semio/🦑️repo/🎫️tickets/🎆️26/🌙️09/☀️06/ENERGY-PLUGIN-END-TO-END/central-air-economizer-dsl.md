# Central-air economizer DSL field

Applied the existing `#[dsl(field)]` tagged-enum contract to `AirEconomizerDesign`, generating both owned and borrowed field interfaces for `AirSystemDesign`. Added JSON fixtures for both unit variants and the parameterized variant, with a Rust test that checks serde wire preservation, DSL field round trips, and borrowed statement shape. The other central-air record field types were already named as implemented in the compiler report; no adjacent missing field trait was reported.

No compiler or test was launched because the shared release owns the available build capacity; the next release must validate the change.
