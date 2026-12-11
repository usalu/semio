# Norm Host Call Signature Audit

Read-only source comparison, 2026-12-10. No builds were run. Paths below are relative to `✏️s/🔌️plugins/📕️norm/🗿️artifacts`; each test path continues through `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/📚️catalogue/🧪️tests/🔬️unit/🦀️.rs`, and the corresponding declaration is in the sibling `📚️catalogue/🦀️.rs`.

- `🏋️en1991`: lines 25 and 72 call `render` with three arguments; its declaration requires four. Append `&semio_plugin::TreeWindows::unhosted()`.
- `🧩️en1994`: line 24 has the same missing windows argument.
- `🪵️en1995`: line 23 has the same missing windows argument.
- `🪨️en1996`: line 23 has the same missing windows argument.
- `🪶️en1999`: line 20 has the same missing windows argument.
- `🫨️en1998`: line 22 calls `render` with three arguments; its declaration requires five. Append `&semio_plugin::TreeWindows::unhosted(), &[]` for the windows and case rows.

The `catalogue_panel::render` and `render_with_cases` dispatches matched their respective declarations in this source scan. Editor `render_body` dispatches and inspected handcrafted dispatches also matched the local arities. These findings do not establish that unrelated calls compile; the shared worktree can change during the audit.
