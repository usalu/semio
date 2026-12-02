# Native Artifact Fixture Evidence

The two simulated Cargo builds emitted compiler-artifact messages without dep-info identifying the selected `lib.rs`. Completed provenance therefore had no source record, and source admission correctly rejected the output. Each fixture compiler now emits a `.d` file naming its source before announcing its artifact, matching the evidence expected of a compiler. Existing source authority and test assertions are unchanged.

The focused suite has not been rerun: `repo test-file` runs the full native-artifacts file, and the Draw build is active under constrained capacity.
