# 🖼️ Bitmap acceptance in the browser (static trial site, release core, 1440 × 900)

The site runs the core from before the fixes below. Fixed rows are changed in the sources only: **not compiled, not run**, to be confirmed with the second core link.

| # | Path | Result | Observation |
|---|---|---|---|
| 1 | Start | works | about 15 s |
| 2 | Input "Flowers 24" | faulty, fixed | every second pixel dropped (24 KiB layer budget): 1 px stems and single petals missing, output downsampled too. Sample data is right. Now one path per colour, 192 KiB |
| 3 | Repaint after Solve | works | not reproduced: repaints live and finally without opening a panel. Pixels are sent as vector rectangle paths |
| 4 | Look before Solve | works | blend plus white stripes is the intended "open" picture |
| 5 | Open pixel with one colour left | faulty, fixed | painted black (bottom ground row, large black areas during a run). Now painted in its colour |
| 6 | Select all (Cmd+A, menu) | works | inspector shows 768 pixels within 1 s. The old native test gave up too early |
| 7 | Click, Shift, Cmd, rectangle, arrows, Escape | works | Ctrl-click opens the context menu (macOS) |
| 8 | Inspector details | fixed, not compiled or re-tested | while a run is shown its own rows replace the static Pixel rows, candidates show what the run still allows |
| 9 | Keep result without a solved selection | faulty, fixed | button offered, answers "The document changed after this preview". Now only offered for solved pixels |
| 10 | Solve, pause, step, resume, abort, dismiss, start | works | |
| 11 | Finalize a partial run | fixed, not compiled or re-tested | Finalize keeps what is shown (editor only, contract rule 8); it is lost on Dismiss, a new run or reload |
| 12 | Change seed while solving | works | run restarts, "Artifact changed, re-applying provisional result" |
| 13 | Collapse selected during a pause | works | only that pixel decided, shown pixels stay |
| 14 | Pin, rule out, allow again, release, Keep, undo, redo | works | |
| 15 | Pin marker | faulty, fixed | marker has the pixel's own colour, so kept or pinned pixels show nothing. Now outlined |
| 16 | All pixels pinned, then Solve | faulty, fixed | after Keep the inspector said "Not solved · 0/768". Now counts them as solved |
| 17 | Contradiction | faulty, fixed | pins that fit nowhere left a mostly blank picture, "Not solved", no message. Now red marks and a "Cause" row. A periodic 64 × 64 output does show "Contradiction" and a red mark |
| 18 | PNG export | works | 32 × 24; before a solve it is refused with a sentence |
| 19 | PNG import | faulty, fixed | ground kept as palette index, so it names another colour and the output is contradictory. Now follows the colour |
| 20 | Reload | works | document is still there; the example picker then reads "No example" (shell) |
| 21 | English, German, light, dark | works | shell leaves command tabs "Open", "Artifact", "Document", "Transfer", "History" untranslated in German |

File pickers and downloads were held inside the page and fed with the exported bytes; the native dialogs are not testable here.

## Shell and site observations

- "Resize Output" form shows the declared defaults (24 × 24, "Periodic" on), not the document's values (32 × 24, off): executing it unchanged alters the output.
- Tool runs panel: every trace row reads only "Collapsed" / "Kollabiert"; in German the "Abschließen" button is cut off.
- A large output overflows its window; the camera does not fit it (Shift+1 does).
- Floating Inspection and Tool runs panels cover the output window.
- The "Fill" button under "Tool" only toggles its highlight.

## Engine

`bitmap_propagation` got "solved" from the scoped-empty job although domains were emptied; the editor now reads the empty domains itself.

After the run (source only): Resize Output and the other document verbs declare no made-up defaults any more (the shell cannot seed a form from the document); the final trace row reads "Collapsed: n pixels decided".

Open: an untouched toggle without a declared default is sent as `false`, so Resize Output ("Periodic") and Change Model ("Periodic Input") can still switch a setting off. A real fix is a shell form seeded from the document: `ActionArgDef.default` is static, and `effectiveActionArgs` in `🧰️framework/🔨️modules/🧩️action-argument-resolution/🟦️.ts` only knows declared, seeded and staged values.
