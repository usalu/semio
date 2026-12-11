# VDI Published Record Test Target

Registered the existing `published-record-corrections` integration test in the VDI inference package and enabled the model's `test-support` feature as a dev dependency. Cargo metadata through the repository's light tool runner confirms the target name, source path, and dev dependency features. All 30 referenced fixture paths exist. Metadata discovery does not compile or run the tests; the coordinated native retry must select the integration target rather than using only `--lib`.
