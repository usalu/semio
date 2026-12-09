//! 🌱️ Companion tests of the host-capacity in-place growth decision against the shared growth fixture.
//!
//! 🧭️ The tests are mounted unchanged from the production tree; the fixture is too large for the decision library's source boundary.
#![cfg(test)]

#[path = "../.."]
mod decision {
    use semio_framework_capacity_decision::{decide_growth, evaluate, grow, Growth, GrowthStep, GrowthWindow};
    use serde_json::{json, Value};

    #[path = "📏️decision/🌱️grow/🧪️tests/🦀️.rs"]
    mod growth_tests;
}
