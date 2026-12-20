# Shared Root Duplicate Definition

Removed one duplicate `advance_captured_into` definition from `🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🧬️contract/🔗️shared-root/🦀️.rs`. The definitions differed only in a local variable name. The remaining method preserves authenticated receive selection and forwards the selected work to the existing advance path; the adjacent recovery method remains unchanged.

Inspected the trait contract and neighboring retained cursor implementations to verify the receive and recovery paths. The original native compile failed with E0201 before this correction; no compiler or test was run for this single-line reconciliation.
