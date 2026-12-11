# EN 1992 trace-row case actions

The existing EN 1992 editor rendered its reference tables through the static shared renderer, then appended the generic browser separately. Trace rows therefore had no direct case action. The catalogue now uses `render_catalogue_with_case_browser::<En1992Cases>` and receives the live document case rows and the same report/settled assessment. Material, case and verification tables, and existing case-aware properties, are preserved. The standalone append was removed so the browser is rendered once.

The catalogue test now supplies the case rows argument and includes bilingual M-04 and M-05 trace-to-case assertions. Existing browser acceptance can exercise M-04. All three modified Rust files passed nightly Rust parser-only validation. No Cargo test or hosted browser result is claimed; execution remains queued with the parent.
