# Office Descriptor Classification Preflight

The app builder classification consumer in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️builder/🧩️app/🏗️try-build-definition/🦀️.rs` validates app and window actions and app and mode commands. Actor actions are not passed to this consumer.

A source scan of XLSX, DOCX and PPTX found no further unclassified action appended after a window helper. The XLSX base editor clones the existing classified `set-cell` for `set-array-formula` and explicitly marks `create-array-formula` Migrated. The DOCX base editor separately constructs `set-run-formatting` as a command and explicitly marks it Migrated; subset implementations delegate to the base. The PPTX base editor uses the editable document kit directly. The shared stdio structural-table helper classifies each of its appended actions Migrated.

The Office composition registers DOCX, PPTX and XLSX base, strict and transitional editor/viewer pairs, plus the IDML editor/viewer pair. IDML uses the document kit without appending actions, empty mode commands, and the shared snapshot-details tree window without appending actions. This is source evidence, not an actual descriptor build. The managed descriptor build remains the authoritative verification.
