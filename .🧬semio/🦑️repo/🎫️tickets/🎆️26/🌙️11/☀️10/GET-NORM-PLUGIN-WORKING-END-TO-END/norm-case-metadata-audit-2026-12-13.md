# Case-enabled Norm Properties metadata audit

Read-only inventory of Properties hooks under `✏️s/🔌️plugins/📕️norm/🗿️artifacts`, 2026-12-13. Paths below are relative to each artifact's `🏅️standards/🔖️1/🪆️subsets/✳️any`.

EN 1998 is a concrete remaining gap: `✏️editor/🦀️.rs:265` calls `render_properties_with_cases` with `en1998_field_meta`, but `✏️editor/🏷️field-meta/🦀️.rs:6` looks up only its static table and :494 admits that result through the mutation vocabulary. It does not consult the typed case vocabulary exposed by `🧬️schema/📐️formulas/📇️catalogue/🦀️.rs:108`. Consequently case input rows lack that typed vocabulary mapping. The independent EN 1993 owner was being fixed concurrently and is excluded from a stale conclusion here.

EN 1990, 1991, 1992, 1994, 1995, 1996 and DIN 4108 directly call `case_input_field_meta` from their `✏️editor/🏷️field-meta/🦀️.rs`. EN 1997 delegates from its editor field-meta owner to `🧬️schema/💡️inferences/⚖️checks/🦀️.rs:359`, which calls the helper with its catalogue vocabulary. This confirms wiring, not exhaustive correctness of every vocabulary entry. EN 1999 uses ordinary `render_properties` rather than the case-enabled hook and is not classified as the same defect. Other non-case-enabled families were not treated as case metadata failures.

Play `20261213T061531915Z-79265-ugyy9l` remained in graph planning and its service retained the plan while a 740 MB capacity request waited. DIN `20261213T061847198Z-83500-vsr3vc` was admitted and compiling at last observation; neither had reached terminal status.


## Family matrix and EN 1999 boundary

| Family | Properties route | Typed case vocabulary |
| --- | --- | --- |
| EN 1990, 1991, 1992, 1994, 1995, 1996 | `render_properties_with_cases` | Direct helper in editor field-meta |
| EN 1997 | `render_properties_with_cases` | Editor delegates to checks `lookup_field_meta`, which calls the helper |
| EN 1998 | `render_properties_with_cases` | Missing helper in inspected editor; repair assigned separately |
| EN 1993 | `render_properties_with_cases` | Parent's concurrent repair adds its case-aware metadata function; avoid asserting a stale cut |
| DIN 4108 | `render_properties_with_cases` | Direct helper in editor field-meta |
| EN 1999 | `render_properties` | No design-case catalogue or case-input vocabulary found in artifact Rust source |
| DIN 16798, DIN 18599 | Custom Properties branches | No case-enabled helper was identified by this inventory |
| ISO 16757, VDI 3805 | Separate editor routing | No case-enabled helper was identified by this inventory |

EN 1999 `✏️editor/📌️panels/📚️catalogue/🦀️.rs` contains the alloy/temper reference catalogue and example documents. Its `🧭️spec-trace/🦀️.rs` enumerates 42 data/check realizations; a Rust artifact scan found no `CaseCatalogue`, `designCases`, `case_inputs`, or case-enabled Properties route. This supports ordinary authored structural inputs and reference/check rows, rather than a silently omitted design-case projection. It does not claim that every ordinary field has correct metadata.

At 06:36:47 both managed handles remained running: Play still in graph planning and the DIN retry compiling. No terminal outcome or current published cohort was established.


At 06:41 DIN retry `20261213T061847198Z-83500-vsr3vc` failed with Cargo exit 101: `🚪️io/📝️text/🧬️mutations/🦀️.rs:262-263` matches `Din18599MutationDsl` inside a match on `&Din18599Mutation`, with consequent ownership/type mismatches. Play remained running and had advanced to `source.served` and Nx authorizer / build-tool integrity verification.
