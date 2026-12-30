# Find follows the indexed text run

28 December 02:29 UTC

Selecting a Find hit uses the text run's existing indexed rectangle. Its intersection with the crop viewport is converted from canvas coordinates to page-local coordinates before being passed to camera framing. This accommodates vertically stacked pages and either side of a spread. Immediate and queued navigation use the same result geometry. An unframed result still selects its page. The camera targets the run rectangle, which is the same granularity as the current highlight.

The new anchor preserves the host's measured fit. Fit Page uses its existing whole-page frame. Fit Width uses the same width, padding and horizontal center with the hit as the vertical center. Actual Size and the current factor use the same zoom. The two existing bookmark modes keep their encoded values and behavior. The transient anchor now distinguishes the Find frame in its seventh value, with no change to document or saved PDF fields.

The geometry source test failed against page-only Find navigation and passed once both paths used indexed framing. Seven pure geometry controls agreed with SQLite. A real four-page PDF fixture was checked in pypdf and MuPDF at 0°, 90°, 180° and 270° with a cropped page on a translated canvas. The exact extracted Rust geometry typechecked before the fit refinement. The 02:28 exact focused suite passed 517 of 517, and the current native regression definition compares actual frame fit at a measured viewport. Native package and mounted browser verification remain pending.
