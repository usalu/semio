# Neutral Chip Edges

## Problem

Heading chips (title chip, number chip) drew their inner vertical edge in a "heading ladder" colour per level (part/chapter tertiary, section/subsection secondary, subsubsection/paragraph primary, …). In the LLM assignment this showed as stray orange and teal lines inside "Aufgabe", "1", "These", "1.1", ….

## Change

- `🧰️framework/🛍️products/📓️print/🖋️latex/semio-window.sty`: the heading ladder (`\semio@heading@ladder@*`, `\semio@heading@color@<level>`, `\semio@heading@rung@<level>`, `\semio@nest@color@resolve`) is removed. Every chip edge is `semio-chrome-border-normal`. `\semio@chip@edges`, `\semio@chip@box`, `\semio@heading@frame`, `\semio@heading@bar` and `\semio@koma@heading@lines` lost their colour argument; all callers (chapter, part, section dispatch, nested paragraphs, chrome chips) were adjusted.
- `semio-table.sty`: the silent project heading blanks the two-argument `\semio@heading@frame`.
- Applied by `neutral-chip-edges.py`.

## Verification

- `build-pdfs.sh` compiles `de.tex` and `en.tex` with tectonic against the real class: no errors, no overfull boxes, 10 pages each; PDFs replaced in this ticket.
- Pages 2 (task, levels 1 and 2) and 7 (logic, level 3 and section) reviewed as images: all chip edges neutral grey.
- Not run: managed `build-llm-*` targets and other Print documents (the change applies to every document using the class).
