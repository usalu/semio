//! 🧪️ Original retained-command and view laws run in their own test owner.
#![cfg(test)]
#![recursion_limit = "256"]
use semio_framework_value_testing_allocator as _;
#[path="♻️metadata/🦀️.rs"] mod metadata_laws;
#[path="📸️checkpoint/🦀️.rs"] mod checkpoint_laws;
#[path="🙅️refusal/🦀️.rs"] mod refusal_laws;
#[path="📮️published-fault/🦀️.rs"] mod published_fault_laws;
