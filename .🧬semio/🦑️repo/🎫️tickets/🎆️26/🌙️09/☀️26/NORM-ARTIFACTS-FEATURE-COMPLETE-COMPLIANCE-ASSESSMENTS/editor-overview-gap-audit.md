# Norm Editor Overview Gap Audit

Read-only source audit of the families outside DIN 4108 and EN 1990/1991/1992/1994/1995/1996/1997/1998. This is a snapshot of a live shared worktree, not a build or runtime test.

## Findings

- ISO 16757 has an exact render-call arity mismatch: `✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:247` supplies three arguments to `catalogue_panel::render`, whose definition at `✏️editor/📌️panels/📚️catalogue/🦀️.rs:150` requires a fourth `&TreeWindows`. The caller must pass the hosted body-specific windows for the trace and reference table rows to page.
- EN 1993 builds its owner verification cases as a passive table (`✏️editor/📌️panels/📚️catalogue/🦀️.rs:28-30`) and passes them to `render_catalogue` (`:83-84`), rather than using the case browser and its Add action. Its editor properties route (`✏️editor/🦀️.rs:249`) uses `render_properties`, not the case-aware `render_properties_with_cases`; no case edit route is established by these calls. The verification table itself provides no Add operation. The shared implementation provides `render_catalogue_with_case_browser` and `case_add_action` in the app-surface case-edit module.

## Hosted windows check

EN 1993 and EN 1999 catalogue calls pass the `TreeWindows::for_body(view_state, body_key)` value created by their editors. DIN 16798, DIN 18599, and VDI 3805 explicitly pass `TreeWindows::for_body` at their catalogue calls. Their catalogue render functions forward those windows to the shared renderer for spec trace and reference tables. ISO 16757 is the exception described above.

No product code was modified and no compiler was run in this audit.
