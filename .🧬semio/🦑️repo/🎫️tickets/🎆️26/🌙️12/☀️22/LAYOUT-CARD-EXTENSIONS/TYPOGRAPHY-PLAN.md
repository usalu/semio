# 🔤️ Typography lane: plan

Source: read-only audit, 23 Dec 2026. Nothing here was run. Paths as in `AGENT-BRIEF.md`.

## Check first
The audit read `layout_story`, `story_run_glyphs` and `IO/🔀️interchange/📕️pdf`. The text lane reports that the mounted canvas and the user's export both lay text out through `begin_addressed_frame`, so these claims may only hold for unmounted code:
- `fontFamily` is ignored on the canvas
- styled runs do not reflow across lines
- a run's paragraph alignment and leading are ignored
- PDF writes raw, unwrapped lines
- threaded frames repeat the story instead of continuing it

Prove each with a test on the mounted path before changing anything.

## Absent, by search
| Order | Feature | Needs schema |
|---|---|---|
| 1 | Space before and after, first-line, left and right indent | yes, ParagraphStyle |
| 2 | Bold and italic that are visible (only regular faces ship) | no |
| 3 | Text wrap around frames: `wrapMode` is stored but nothing reads it | no |
| 4 | Vertical alignment in text frames | yes, text frame |
| 5 | Lists and tab stops | yes, ParagraphStyle |
| 6 | Page number and running header fields | yes, story text token |
| 7 | Hyphenation in English and German | yes, language and switch |
| 8 | Find and replace | no |
| 9 | Widow and orphan control | yes, ParagraphStyle |
| 10 | Style inheritance (`basedOn`) | yes, both styles |

Also: overset text has a preflight error but no mark on the canvas; the baseline grid snaps frames, not text lines.
Out of scope for this ticket: tables, right-to-left and non-Latin fonts. They need their own tickets.

## Order of work
1. Text lane finishes the shared layout and exposes line and glyph positions.
2. Schema lane adds all style fields in one change, after groups.
3. A typography agent takes `ENG/🎬️scene/{📄️paragraph,🧵️flow,🧵️text-engine}` from the text lane and works down the table.
