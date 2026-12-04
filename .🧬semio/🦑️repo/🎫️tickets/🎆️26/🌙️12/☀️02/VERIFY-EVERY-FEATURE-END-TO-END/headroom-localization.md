# Headroom Localization Verification

The imported JSON reason enum is widened to `string` by TypeScript. The implementation now derives `ElasticHeadroomReasonV1` from the localized message keys, allowing type-safe access while retaining the schema as the source of the messages. The test verifies that the enum and message keys agree.

Shared fixture inputs cover zero and unknown host free space. For all six reasons and both languages, the Bun test compares the rendered output against Python's independent `str.format` implementation. Python runs in UTF-8 mode for Windows. The existing independent planning oracle is called once with a batch of cases to avoid its prior process-startup timeout.

Verification: `repo tools exec bun -- test ./.../headroom/🧪️tests/🟦️.ts`: 7 tests passed, 212 assertions. An initial run exposed an encoding failure in the new oracle and an existing timeout; both were corrected and the suite passed. `repo typecheck --no-importers` and `repo test-file` were waiting on the shared base snapshot lock and were cancelled; typechecking was not completed in this subtask.
