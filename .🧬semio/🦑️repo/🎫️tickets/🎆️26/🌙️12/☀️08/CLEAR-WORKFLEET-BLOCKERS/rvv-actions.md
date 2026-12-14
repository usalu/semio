# RVV actions (12/12 08:06)

Method: scratch in `🗑️generated/rvv/` (state.json = 135 REV restores with A/B blobs, xref.json = identifier cross-reference, defs-elsewhere.json, lines-elsewhere.json). Inputs: stl-tools/rev-restore-log.json.

| action | path | evidence |
|---|---|---|
| restored A c1a63333 (was B c8c48611) | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/🦀️.rs` | all 9 B-only test fns and 149 of 181 B-only lines now live in sibling `🔬️published-record-corrections/🦀️.rs`; A = deliberate test split, B duplicated them |
| restored A f511be7e (was B 3ce9bcf8) | `🌎️hub/Cargo.toml` | B added 12 xlsx composition members (`📊️xlsx/{🌉️transitional,🔒️strict,🧱️base}/{✏️editor,👁️viewer}[/🪪️registration]`) whose directories no longer exist; A = deliberate xlsx composition collapse; B would break workspace load |
| left (already not B) | en1993 `🧬️mutations/🪜️general-materials/🦀️.rs` | TS2 re-applied split at 07:55, B-only symbols moved to general-cases/📋️cases |
| left (current != B) | dsl idiom unit test, store document-codec-replay test | edited after REV (06:35), not touched |
| kept B | remaining 130 | see result-rvv.md |
