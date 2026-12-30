# XLSX pane interface preflight

The Sourcing component lock dependency path reaches the XLSX base IO and mutation crates; this lock graph alone does not prove a specific compiler unit. The mutation root declares and aggregates set-worksheet-pane. Its Rust manifest declares the worksheet-cells and XML dependencies. The worksheet-cells library root publicly re-exports PaneEdit, pane_view_revision, and worksheet_pane_patch, and the pane leaf calls their declared signatures.

The text mutation encoder and decoder both use worksheet, workbook-view-id, revision, freeze, and optional restore, matching the Rust leaf fields. The editor workbook commands import the same SetWorksheetPane leaf. No concrete name, dependency, quote, or schema compile blocker was established in this bounded static inspection. This is not a compiler or behavioral verification.

Evidence: base/🧬️schema/🧬️mutations/🦀️.rs:147,174; base/🧬️schema/🧬️mutations/🧊️set-worksheet-pane/🦀️.rs:5,17,30,39; base/🧬️schema/🔺️diff/🪡️worksheet-cells/🦀️.rs:41; base/🧬️schema/🔺️diff/🪡️worksheet-cells/pane.rs:14,149,160; base/🚪️io/📝️text/🧬️mutations/🦀️.rs:80,123; base/✏️editor/🎮️commands/workbook.rs:123. All paths are under ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base.
