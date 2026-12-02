# EN 1993 workspace green run, 2026-11-30 (status: compile fixes done, final run pending)

## Compile fixes (all under `🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/`)
- `🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs`: mirrored the EN 1994/1990/1997 sibling shape. The decode call is now wrapped in `original_owners::with_decoding(|native_owner| ...)`, takes `&mut |record, snapshot_output, native|` and passes `native_owner, &mut output`. `.result.is_ok()` is used. `{error}` became `{error:?}` because `OriginalSnapshotRefusal(pub String)` has no Display.
- `✏️editor` panel and command unit tests: the globs from `crate::panels::*` no longer carry the framework items, so the tests import `FRAMEWORK_PANEL_TAB_{CATALOGUE,INSPECTION,ARTIFACT}_ID`, `PanelGroup`, `ArtifactView`, `ConfigView`, `NoConfig` and `En1993Snapshot` explicitly, as EN 1994 does. `Host::live` takes the snapshot by value.
- `✏️editor/🧪️tests/🧰️context/🦀️.rs`: `view_state` takes `Arc<ViewModel>`, so `.into()` was added.
- `🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs`: `fat.method` is `FatigueMethod`, compared with `FatigueMethod::SafeLife` (stale string API).
- `🧬️schema/💡️inferences/⚖️checks/🔗️special-checks/🥫️thin-walled-section-checks/🦀️.rs`: the test tuple is typed `(f64, f64, f64, f64)` (E0689 `powi` on an ambiguous float).

## Run history
r1 surfaced the text-snapshot error. r3 surfaced the `powi` error. Later runs hit framework or infrastructure failures (SIGTERM, live-tree snapshot refusal, missing TS export, reset-intent crash) and scheduler queueing. The last run, resubmitted via `nested-rerun.sh en1993 e1`, was still queued in the scheduler when this report was written. No test has executed yet, so runtime failures, if any, are not yet known.
