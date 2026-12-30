# Native GAEB subdescription projection

The Rust GAEB codec appends numbered subdescriptions in source order after each position's local detail. Each subdescription keeps its explicit outline, original quantity token and unit, response flags, and formatted detail. References resolved later include the subdescriptions of the target position. The parent position keeps its own title, quantity, unit, and price.

The codec rejects ambiguous subdescription numbers, missing required elements, out-of-range quantities, and invalid response flags. It adds one commercial warning per position for required responses and one for monetary fields. Those warnings block bid export. Checked X85–X87 imports reject unsupported commercial terms. The X84 reply viewer retains its existing projection and the checked bid importer continues to enforce its pricing restrictions.

The publisher's GAEB 3.4 library schema supplied the number range, decimal precision, and flag constraints. The six native tests exercised shared fixtures, reference expansion, phase boundaries, bid eligibility, and response validation. Five tests reproduced the missing behavior before implementation. All 43 tests passed with Cargo stable, the locked dependency versions, and ticket-local build output.
