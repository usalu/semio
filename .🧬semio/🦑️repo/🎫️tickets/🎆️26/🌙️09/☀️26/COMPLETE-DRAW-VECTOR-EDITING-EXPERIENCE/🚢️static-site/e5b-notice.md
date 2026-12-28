# e5b notice (fallback if e6 fails; prepared, nothing built)

e5 unchanged, only `preview` (the notice's first line) of draw in `🪪️site/🔣️.json` replaced by:

- EN: Warning: a drawing with more than about 40 pencil strokes may not open again. Export it before that.
- DE: Achtung: Eine Zeichnung mit mehr als etwa 40 Bleistiftstrichen lässt sich vielleicht nicht wieder öffnen. Vorher exportieren.

Measured (a212240848d584012, 27 December): 59 wavy strokes do not open again after a reload, also in the placed e5; "about 40" leaves a margin below that, the true limit is not known. On windows under 700 px the line is cut off after its start until "Details" is opened; "Details" then shows it in full.
