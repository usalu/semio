# Stock Argument Form Repair

The retained Process3D interaction test failed because it expected the first requested effect to be `LoadDocument`. The stock command emits that effect internally, but mounted typed-operation publication wraps it as `LoadOperationDocument` with an operation origin. The test now searches for that typed load, verifies its origin, and retains the cylinder content and cleared-timeline assertions. A missing typed load still fails the test.

Changed: `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🎮️interaction-behavior/🦀️.rs`.

The full native test run is coordinated separately; no concurrent Cargo build was started for this change.
