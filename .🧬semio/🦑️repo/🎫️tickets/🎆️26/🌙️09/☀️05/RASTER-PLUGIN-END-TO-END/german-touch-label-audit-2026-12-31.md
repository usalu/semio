# German Raster touch selector audit — 2026-12-31

The existing [touch scenario](site/touch-retouch-device.ts) uses semantic roles for menu, editor, source control, sliders and status. Device contexts currently use en-US; actual German mounted rendering has not been run.

| English | German | Selector and owner |
| --- | --- | --- |
| Menu | Menü | button, exact; Shell MenuBar/🟦️.tsx:12–16 |
| File / Edit | Datei / Bearbeiten | menuitem under compact menu. The shell delegates labels to menuBarV1; these are expected localized names, but the authoritative menu definition was not located in this audit and should be confirmed in the mounted German run. |
| Add pixel layer | Pixelebene hinzufügen | button, exact; Paint2dHost/✍️editing/🪧️no-layer/🟦️.tsx:8–10, 23–33 |
| Image editor | Bildeditor | application, exact; Paint2dHost/✍️editing/🟦️.tsx:32–34,65–66,1185 |
| Import Image | Bild importieren | menuitem; Raster component/🔣️.json:4277–4286 |
| Imported Image | Imported Image | This is an authored document layer name, not a localizable control; use the existing selected treeitem and layer ID. Raster editor/🚪️io/🧩️composite-and-media/🦀️.rs:320 and editor/🎞️reserved-import/🪜️base64/🦀️.rs:665. A caller-supplied layer name can override the default. |
| Export PNG | PNG exportieren | menuitem, localized manifest label; Raster component/🔣️.json:4977–4986 |
| Execute | Ausführen | button, exact; ShellHost/📝️staging/🟦️.tsx:6,20 |
| Choose source point | Quellpunkt wählen | button with aria-pressed, exact; Paint2dHost/✍️editing/🟦️.tsx:57–58,89–90,1206 |
| Source point set | Quellpunkt gesetzt | status text, not a status accessible name; filter by text; Paint2dHost/✍️editing/🟦️.tsx:57,89,1016,1208 |
| Size / Strength / Hardness | Größe / Stärke / Härte | slider, exact; Raster editor/🗣️terminology/🦀️.rs:200,213–214 |
| Undo / Redo | Rückgängig / Wiederholen | menuitem; Raster component/🔣️.json:11789–11797,11851–11859. Prefer exact names or a whitespace/end suffix over JavaScript word-boundary assumptions. |

All source paths above are under the workspace; Raster editor means ✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor. Paint2dHost and ShellHost are under 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements. Raster component means 🌎️hub/🧩️compositions/🖨️raster/🧩️component. Controls derive from current live source and must be confirmed on the exact new packed site. No browser was launched.
