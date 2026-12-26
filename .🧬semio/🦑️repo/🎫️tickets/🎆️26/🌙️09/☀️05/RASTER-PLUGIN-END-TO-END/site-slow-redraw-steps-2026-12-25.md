# Steps to get the slow redraw after reload (2026-12-24, first 6179 build, `site-w`)

1. Empty storage, open the page, wait for the editor (about 60 s). Click "Add pixel layer".
2. Open the Artifact panel, click the layer row, press `b`.
3. Draw strokes: 60 check-ins were reached in 15 minutes with one step every 10 s (brush and eraser strokes of 14 points, about 90–170 px long, size 9 to 49, on the 512×512 canvas, with 8 undos and 8 redos). Strokes made one by one with a few seconds between them are enough; nothing else was in the document.
4. Reload. The canvas fills tile by tile with a progress bar and "Cancel rendering"; the full picture was there after about 2.5 minutes. History was already complete.

Smaller cases for comparison, same build: 4 strokes plus 1 erase: about 60 s; one 500×500 image: about 40 to 80 s; one 700×700 image: more than 2 minutes. The time until the editor itself appears (about 40 s) is part of all of these.
