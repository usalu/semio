# Curation Domain Boundary Verification

Relative curation adjustments previously added an arbitrary signed 64-bit delta before clamping. A nonzero count plus the maximum delta overflows in checked builds and wraps in unchecked builds, contrary to the advertised availability clamp. The domain now uses saturating addition before the existing clamp.

The shared fixture covers signed extremes and ordinary positive and negative adjustments. The schema unit regression reads it through serde_json, checks its expected counts against a widened integer calculation, and checks the actual domain decision through curation_set and curation_delta. The separate decimal.js oracle in this ticket independently agrees with all four fixture cases. Run it from the repository root with repo tools exec node -- <ticket>/curation-delta-oracle.cjs.

The targeted operations-crate Cargo test was started through repo cargo from the curation workspace; it reached the managed capacity queue but was cancelled after 46 seconds waiting, while the parent's interactive build and development server held capacity. No Rust test ran. The attempted combined domain/extensions command was launched from the root workspace and failed to locate the curation package; it does not establish a test result. Current extension and interactive results are therefore unverified by this investigation.
