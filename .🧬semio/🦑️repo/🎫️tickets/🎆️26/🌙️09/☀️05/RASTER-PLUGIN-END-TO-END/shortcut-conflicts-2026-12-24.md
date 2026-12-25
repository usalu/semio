# ⌨️ Raster shortcut conflicts in l3 (2026-12-24)

## Result

No certain conflict in the raster editor, so no binding, fixture or label changed. `shortcuts.test.ts` passes (bun 1.4.2, 2 tests, 70 assertions). The labelled bindings (`Q`, `Shift+Y`, `Shift+F`, `Esc`) already have EN/DE labels in l3.

Checked by reading, not in a running browser: raster bindings, tool and utility keys and held canvas keys; the shell table `🔣️shell.json`; the framework selection verbs; the React key handler. The wgpu handler was not traced.

- No chord is declared twice by raster (the law).
- Only overlap with the shell table: `Escape` (dialog and introduction scope; not reserved against apps).
- `mod+a` and `Escape` are also framework selection defaults (select all, clear selection). They yield to the app's binding by design.
- Raster binds no chord a browser keeps from pages (Ctrl/⌘+N, T, W, Shift+N, Shift+T, Shift+W, ⌘+Q). The handler calls `preventDefault` for app, tool and utility keys, so `mod+d`, `mod+e`, `mod+g`, `mod+j`, `mod+=`, `mod+-`, `mod+0`, `mod+shift+i` do not also trigger the browser.

## Against Photoshop

The overview file has no Photoshop column; this compares with Photoshop's defaults from memory.

| Raster | Photoshop | Why it stays / Warum es bleibt |
| --- | --- | --- |
| Shift+T Free Transform | Ctrl/⌘+T | browser keeps Ctrl/⌘+T / der Browser behält Strg/⌘+T |
| Ctrl/⌘+Shift+↑↓, Ctrl/⌘+Alt+↑↓ layer order | Ctrl/⌘+[ ] and Shift | shell navigation uses mod+[ ] / die Shell-Navigation belegt mod+[ ] |
| V Move, Shift+V Select Layers; M, Shift+M | Shift cycles a tool group | one key per tool / eine Taste je Werkzeug |
| Shift+R Smudge; R held rotates the view | R rotates the view | R matches Photoshop / R wie in Photoshop |

## Open / Offen

| # | English | Deutsch | Owner |
| --- | --- | --- | --- |
| 1 | German and Swiss layouts: `[` and `]` need AltGr/Option, which the matcher treats as typed text, so brush size has no key there. | Deutsche und Schweizer Tastatur: `[` und `]` brauchen AltGr/Wahltaste; das gilt als Texteingabe, die Pinselgröße hat dort keine Taste. | framework matcher, or a product choice of second keys |
| 2 | Layouts where `+` is its own key: `mod+=` does not match Ctrl/⌘ and `+`, so the browser zooms the page. The chord grammar cannot spell `+`. | Tastaturen mit eigener `+`-Taste: `mod+=` passt nicht zu Strg/⌘ und `+`, der Browser zoomt die Seite. Die Akkordschreibweise kann `+` nicht ausdrücken. | framework |
| 3 | With a tool or utility active, the first Escape leaves it; only the next one discards the filter draft. | Bei aktivem Werkzeug verlässt das erste Escape dieses; erst das nächste verwirft den Filterentwurf. | framework order, probably intended |
| 4 | Escape and mod+a go to the filter draft and pixel selection, so "clear layer selection" and "select all layers" have no key in raster. | Escape und mod+a gehören dem Filterentwurf und der Pixelauswahl; „Auswahl aufheben“ und „alle Ebenen auswählen“ haben in Raster keine Taste. | product choice |
| 5 | Ctrl+Alt+↑↓ may be taken by the system (Linux workspaces, some Windows graphics drivers). Not verified. | Strg+Alt+↑↓ kann vom System belegt sein (Linux-Arbeitsflächen, manche Windows-Grafiktreiber). Nicht geprüft. | verify on those systems |
| 6 | Shell, not raster: `mod+shift+n` and `mod+shift+w` are kept by Chrome; `mod+alt+e` is AltGr+E (€) on German Windows. | Shell, nicht Raster: `mod+shift+n` und `mod+shift+w` behält Chrome; `mod+alt+e` ist auf deutschem Windows AltGr+E (€). | shell table |
| 7 | Shell and tool runs share `mod+shift+enter` and `mod+alt+arrowright` (raster's tools start no runs). | Shell und Werkzeugläufe teilen `mod+shift+enter` und `mod+alt+arrowright` (Raster-Werkzeuge starten keine Läufe). | framework |
