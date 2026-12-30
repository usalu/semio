# Cross-drawing clipboard style audit

## Pasting a dimension silently replaces its text style

In `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/🧭️edits/📋️clipboard/🦀️.rs`, `collect` follows a dimension entity to its dimension style but has no dependency traversal for the dimension style's own text style (lines 29–55). When the target drawing lacks that dimension-style name, `Paste::named_entry` copies the record and unconditionally replaces `text_style_handle` with the target header's current text style (lines 126–145).

Reproduction: in drawing A, create a dimension style named `ARCH` using a distinctive non-default text style, and apply it to a dimension. Copy the dimension and paste into drawing B, whose style table lacks `ARCH` and whose current text style differs. The pasted `ARCH` record points to B's current text style; the dimension's text appearance changes without notice. A complex linetype's dash style is similarly overwritten with the current text style, and its original style is not collected. This concerns a new named record; same-name target-style collision has its own policy question.

Add a language-neutral fixture with source and destination drawings, unique dimension and text style names, and a dimension referencing the former. Verify the copied style references the copied text style and that independently read saved DWG records preserve the relation and appearance. Add the analogous text-bearing linetype case. Traverse and remap style dependencies instead of replacing their handles. The finding is source-derived; no running desktop reproduction or test was executed.
