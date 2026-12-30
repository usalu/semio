# Graphic batch matching audit

- `graphic-review.ts:55–67`: Review rows show the source filename and code and the destination title, but omit `entry.context`, which source readers can supply with the source position title. Position codes can recur across projects; the review asks users to check destination titles without giving them the source title needed for a direct comparison. Show source context alongside each proposed destination.
- `attachments.ts:177–185`, `supporting.ts:142–147`: The individual “Include in export” action silently assigns a graphic to the currently selected destination position, regardless of its source code. A position selected for an earlier file can therefore carry over to another graphic; the include action does not disclose this assignment. Make the intended destination explicit at inclusion and show source context.
- `graphic-review.ts:48`: Missing, unbound, and ambiguous matches are disabled and cannot be reassigned in the batch review. Users must leave the batch flow and include and assign these files individually. Offer explicit destination selection for these cases, with source context and duplicate-code disambiguation.

This is a static read-only audit; no runtime tests were run.
