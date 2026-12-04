# Host Pixel Work Failures

The combined native log `native-editor-repairs-combined-current-20261204T2003Z.log` reports 17/27 host tests passed, including `pixel_candidate_yields_after_an_allocating_step_and_resumes`. Five failures are in pixel-work. Three used the neutral fixture’s obsolete 4096 points, whereas both Raster Rust and TypeScript schemas authorize at most 2048. The fixture now specifies 2048 and a 16384-byte page, preserving a two-page maximum-point boundary. SQLite independently confirmed 2048 × 16 = 2 × 16384.

The canonical destination test inserted an existing key on its second branch. Each equal/collision branch now owns a separate source, preserving both result and refusal assertions. The replay foreign-caller test attempted its assertion before it had evidence that the first source binding was admitted and with a one-item outer receiving scope. It now waits for actual paid first progress and uses the caller’s real funded scope while keeping the original candidate grant and zero-work refusal assertion.

These are test-only changes. No fresh native host run has been made; the remaining five non-pixel host failures belong to the initializer cluster and were not changed here.
