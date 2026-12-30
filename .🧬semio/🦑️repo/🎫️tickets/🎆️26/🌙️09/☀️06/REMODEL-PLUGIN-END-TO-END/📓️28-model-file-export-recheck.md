# Model file set export recheck

During this read-only check, `modelFileSetAsGlbV1` was present again at `ShellHelpers/🧊️model-file/🟦️.ts:29`; `document-load-effects` imports the exact owner. It accepts a command only when its app-level or mode command declares the hidden `fileModelSetAsGlb` argument. `modelFileSetV1` and its `modelGltfFileSetStepsV1` conversion owner were also present. The absent-export report therefore does not describe the rechecked live file; it does not establish when or why it changed.

The renderer React test config registers `🧊️model-file/🧪️tests/🚚️import/🟦️.ts`. It exercises multi-file set conversion through the import path and direct refusal, size and cancellation cases for `modelFileSetV1`; it does not directly assert the selector helper by name. No production edit, test run or browser launch was made.
