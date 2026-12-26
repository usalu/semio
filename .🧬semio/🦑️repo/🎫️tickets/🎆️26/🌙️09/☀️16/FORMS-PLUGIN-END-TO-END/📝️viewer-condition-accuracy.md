# Viewer condition accuracy

The condition evaluator treats a bare variable or truthy expression as true only when its value is boolean true. The viewer previously described this as an answer being present, which misrepresented false and non-boolean answers. The shared English/German fixture now specifies true/not true, and the Rust and TypeScript descriptions use the same wording.

The focused TypeScript fixture failed on the old wording before the change. The shared fixture is also consumed by the Rust walkthrough tests.

The TypeScript walkthrough test passed all five cases after the wording change. The Rust run was requested through repo test-file and has not returned yet.

The shared answering renderer emitted an empty PNG data URL when an image source was absent or empty. It now renders a localized textual placeholder, retaining authored alt text, while nonempty sources still render as images. Fixture cases cover missing, empty, and valid sources in both languages; the Rust test run is pending.

The first Rust test-file request expired without returning a result after approximately five minutes. A post-change request remains pending; Rust validation is not yet established.
