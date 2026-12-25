# 🏷️ Generated names (coordinator, 2026-12-23) — to do on the copy, after the mutation agents
- Never store a generated name ("Door 3", "Opening N", storey, view, sheet, type names). Store only what an author typed; otherwise store a number and form the shown name at display time from kind, number and the reader's language. An authored name always wins.
- The number must be assigned deterministically when the event is applied (not carried by the client), so concurrent creates get different numbers. Put the field into the schema step so mirrors change once.
- One naming function, used by outliner, properties, tags, schedules, announcements and pickers.
- Exports (IFC, gbXML, schedule CSV): project language if the model has one, else the exporter's language; say which in the file or notice.
- Undo: keyboard cursor agent's stored `Door N` / `Window N` (built-1223-keyboard.md). Existing example files keep authored names.

## Queue for the next free agent slots
- Compiler-style review of the copy inference crate `⛰️terrain` (from bim-perf, release blocker: compile errors against value types and framework predicates, incremental == fresh, nothing linear on a point edit; known limits: pad change rescans all triangles, contours/surface/result are whole-terrain, no TS twin or result schema yet).
- Item 38 English-only fault texts and property values (bim-browser audit section B), before 1223f.
- Editor items on the copy: pin, dimensions, detailing, callouts, view templates, line weights, hatches (hide-category command must use set-view-category-override).
- Wire bim-perf inferences in the copy: add roof-forms, units, georeference, foundations to model Cargo.toml members (only winders is there; rows in registry-rows-1223.md); stair-runs calls winders::fan and reports winder treads/angle/going; annotation-layout feet-inch formatter uses units::format; foundations mesh into SolidBuilder; terrain rows.
- Close name gaps (built-1223-names.md): tags, schedule outputs, mounted gbXML, remaining export paths show only the number.
- Keyboard fixture: copy the `calls` of the host fixture `Canvas2dHost/🧪️tests/🧫️fixtures/🎯️keyboard-cursor/🔣️.json` into the BIM gesture fixture (in "draw a wall" the gesture runs from key index 2); host side done by bim-browser, meta record unchanged.
- After the merge: terrain tin::circle_side can call the framework in_circle2d (bim-live made it exact, uncompiled).
- After the merge: 3D window honours view graphics; pin marks in 3D and section; IFC line styles; inputs for template phase, top, bottom (built-1223-views-pin.md gaps).
- Language leftovers (built-1223-texts.md): tags, sheet tables, gbXML IO serializer show numbers only (need the project language); DXF/DWG/XLSX lossy notes, bim.hub.* diagnostics, presence action names, wall location values are English only.
- Missing tests (built-1223-detailing-2.md): entity rows, new tools, drafting-view creation, IFC mappings; no IfcFillAreaStyle; DXF unchecked.
- Rebase features1223 onto ~/.frz/converge1223/r2/merged (1223e goes in first, agreed with bim-live); overlap list in converge-1223e.md (116 common files); give `probe` a free BimPreview field number (4 is underlay). After all copy agents finish.
- From review-1223-schema.md, fix after the editor agents finish: wrong mut-any-197/198/200/201/223/224/225 paths in editor files, missing `winders` and `detail_number`, export-model not a workspace member, two files that do not parse. The `point`->`seed` energy Material fix is also needed in LIVE (tell bim-live).
- When T/predicates-shared-1223.patch is in live: terrain `tin::in_circle` delegates to `in_circle2d_tied`.
- Final rebase of features1223-r1 onto live after bim-live: includes plan-drawing, hubs `seed`, in_circle2d (+ predicates-shared tie rule), large-coordinates framework patch, and IFC unit handling (T/ifc-units-1223.md: IFC import 🦀️.rs needs a manual merge, to_si returns Vec<Note>; 🌊️stream, Cargo.toml, export notes, model Cargo.lock).
- After first compile: apply T/large-coordinates-shared-1223-bim.patch (shared subtract-first-point helper); 3D viewport still sends absolute f32 positions (rebase BIM world positions on a local origin; glTF export likewise). Latency reference: 25 tools have no scripted interaction (references-1223.md).
