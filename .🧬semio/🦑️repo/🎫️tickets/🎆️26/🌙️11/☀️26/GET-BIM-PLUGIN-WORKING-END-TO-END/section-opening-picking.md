# Section opening picking

Unfilled opening hit regions now intersect the finite horizontal extent of the section plane. Openings outside it, including zero-width contacts with either end, create no pick region. Vertical bounds are unchanged. The view inference clips solids to the same horizontal extent; the picker uses a scalar intersection rather than adding a dependency on its polygon clipping implementation.

The shared JSON fixture covers eight intervals. The polygon-clipping library produced the same intersection for every case. The managed Rust test was submitted before the implementation and timed out after 300 seconds and scheduler job `389dead7-f73e-45ba-b4b2-8bb646ea0710` was cancelled without a result. View crop clipping of unlined targets is a separate existing limitation.

The same test was retried through the repo CLI as run `20261226T132322001Z-24423-uhe2uy`. The selection and hover use the unchanged opening element ID and the hit target retains its host ID.

The retry is waiting for managed Cargo capacity: it requested 1810 MB and reported a 2021 MB initial shortfall, with other graph and staging jobs ahead.
