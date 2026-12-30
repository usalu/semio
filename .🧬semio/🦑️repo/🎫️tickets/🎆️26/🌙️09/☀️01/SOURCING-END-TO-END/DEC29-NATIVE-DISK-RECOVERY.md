# Dec 29 native disk recovery

The managed capacity query observed the disk hard floor. Removed eight inactive generated test-package caches from the previous S26 test run. The Cargo cache marker, ordinary directories, package hash entries, timestamps and absence of open files were checked immediately before deletion. The package source, staging folders, other test caches and release outputs were preserved.

Available storage before: 16302895104 bytes. Available storage immediately after: 22691991552 bytes.

- `semio-s-artifact-sourcing-curation-editor-tests`
- `semio-plugin-tests-12-2`
- `semio-s-artifact-sourcing-curation-history-conflicts`
- `semio-s-artifact-sourcing-curation-pane-smoke`
- `semio-s-artifact-sourcing-curation-history-edits`
- `semio-s-artifact-sourcing-curation-history-close`
- `semio-s-artifact-sourcing-curation-history-inputs`
- `semio-s-artifact-sourcing-curation-harness-mount`
