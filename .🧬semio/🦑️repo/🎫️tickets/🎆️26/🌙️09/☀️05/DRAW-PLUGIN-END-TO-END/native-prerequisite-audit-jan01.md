# Draw native prerequisite audit

At 10:56 UTC the pinned official native producer `20270101T103925219Z-15475-hldray` was still running with verdict `unverified`; its earlier output was waiting for governed host capacity. A same-day local managed-run scan found recent Draw `repo test-rust` runs either cancelled (nine newer examples) or still running/unverified; the latest scoped fleet Cargo check `20270101T060005863Z-68360-yio5sh` failed with exit 2. None proves the current native compilation or tests. A `repo test-file --dry-run` request itself waited for admission and was cancelled before starting any runtime.

The currently cached browser module is stale, not a valid native verification substitute. Comparing the component source roster to current physical source hashes returned stale for all four targeted Draw files (`20270101T105808364Z-37976-vc7th2`):

- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🔨️modules/🏠️host/🧰️owned/🔏️digest/🪞️duplicate-rewrite/🦀️.rs`, whose new resumable reference cursor has an unrun owned/cold parity test.
- `🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🦀️.rs` under the same Draw root, with recently changed inherited XML space, computed font size, letter spacing and mixed-run whitespace. The four matching native fixture tests have not run.
- `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎛️edit-selection/🎚️panel/🦀️.rs` and its parent `🎛️edit-selection/🦀️.rs`, whose hidden-ancestor Tab and duplicate selection native/mounted tests remain unrun.

These are risk priorities based on uncompiled scope and stale cached source, not observed compiler errors. Bun, SQLite and Chromium oracles validate their respective implementations but cannot prove Rust compiles. The cross-root duplicate Boolean event is still a documented work in progress, not an accepted native mutation.

The next safe step is to leave the existing native producer in the governed queue and inspect its exact terminal receipt and full emitted source roster when it finishes; no prior artifact should be promoted as a substitute. When normal capacity permits native tests, prioritize exact selectors through the supported `repo test-rust --` interface, for example:

```text
repo test-rust -- semio_s_artifact_draw_drawing_host_tests::owned::retained_mutation_authority_tests::duplicate_laws::retained_duplicate_matches_cold_reference_rewrites
repo test-rust -- semio_s_artifact_draw_drawing_read::deserializers::artifacts::svg::v1_1::any::document::tests::unpositioned_svg_spans_keep_shared_mixed_whitespace_in_one_run
repo test-rust -- semio_s_artifact_draw_drawing_editor_commands_tests::nudge_selection::tests::eight_back_to_back_nudges_move_the_selection_by_eight_steps
```

The selectors were derived from the current module mounts and Cargo package manifests; they were not run. Narrow filters still compile their dependency closures. The relevant selection and SVG fixtures are described in `tab-hidden-ancestor-jan01.md`, `duplicate-select-copies-jan01.md`, `svg-unpositioned-span-space.md`, and `duplicate-boolean-jan01.md`.

Fleet host telemetry briefly reported `g1-m08` free, but its readiness remains unverified/held; other registrations were offline, degraded or constrained. Supported fleet operations and Cargo return paths do not replace the required managed native browser-generation record. No build, test execution, scheduler modification, worker drain change or policy change was made during this audit.
