# Blueprint resize of thin frames

Layout accepts any finite positive frame size. Its Blueprint resize gesture previously applied a one-point minimum to both dimensions. Lengthening a quarter-point rule from a side handle could change its thickness and shift its position on the untouched axis. For a selection narrower than one point, group scaling also divided by one point, leaving the painted group short of the handle position when pulled across.

The gesture now uses the smaller of one point and the original size as each dimension’s minimum. This retains the existing interactive limit for ordinary frames and preserves a thin frame’s starting thickness until the user expands it. Multi-frame scale factors use the actual selection extent. Single-frame bounds, selection handles and the multi-frame preview all use the same resize calculation.

The [language-neutral fixture](/Users/ueli/Documents/semio/✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖼️canvas/🖐️gesture/🧪️tests/🧫️fixtures/thin-resize.json) covers horizontal and vertical single rules and a stack of rules resized along both axes. The native witness follows press, drag, cancellation and release. It checks transient bounds, the handle box and every committed frame, and requires cancellation to emit no mutations.

Independent SQLite affine geometry matched all expected frame and selection bounds in run `20261227T080958582Z-39342-71qqy8`. The repository-pinned Rust parser accepted both edited files in run `20261227T080943835Z-38476-778l69`. Native execution is pending. The frozen POC sources were untouched.
