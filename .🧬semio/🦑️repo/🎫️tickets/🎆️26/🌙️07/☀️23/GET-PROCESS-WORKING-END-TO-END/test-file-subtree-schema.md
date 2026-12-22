# Test File Subtree Schema

The live test-file TypeScript argument parser references `definitions.Subtree.const.option`, and native subtree planning deserializes the same object for `maximumEntries`, `maximumDirectories`, and `maximumClassificationBytes`. The live schema lacks the definition. Therefore promotion refuses the missing reference and the native subtree owner cannot read its limits.

The peer read attempted while the live promotion was under capacity contention and did not return source; both self-initiated waits were cancelled. No limit values were invented and no production file was modified. Exact peer schema recovery is needed to preserve the intended finite traversal bounds.

## Recovery

Both recovered peer schemas agree byte for byte; the only difference from live was the missing definition. Restored `--subtree`, 4096 entries, 128 directories, and 8388608 classification bytes exactly. The resulting schema SHA-256 `94a4091ea013ba4421769f285d95f8df2105027a900bccfc8c3ba5adb95b5517` matches both peers. JSON parsing and exact values passed locally; full promotion remains for the foreground retry.
