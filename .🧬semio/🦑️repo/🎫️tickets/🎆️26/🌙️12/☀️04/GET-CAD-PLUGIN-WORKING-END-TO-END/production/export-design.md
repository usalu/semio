# 📦️ Patch 33: a model space export that keeps the whole document (design, not built)

## Today
`export_spatial_json` writes `schema`, `revision`, `models[{id, childId, semioModel}]`, `breps[{childId, snapshot}]`. Object settings (layer id, group id, colour, material, hidden, locked, extents, typology) travel in each element. Lost without a word: the definitions those ids point at (`layers`, `nodes`), `annotations`, `constructionPlanes`, `referencesByModelDefinitionId`, `drawings`.

## Schema (`🚪️io/🗺️spatial/🧬️schema/🔣️.json`)
Six more required members, each in the snapshot's own type and referenced from the snapshot schema: `layers`, `nodes`, `annotations`, `constructionPlanes`, `references` (model definition id → rows), `drawings` (`{childId, snapshot}`, like `breps`). `revision` stays 1: no old files to read; the fixtures are rewritten by hand. `decode_modelspace` checks the exact member list, unique ids, and that every element's layer and node and every annotation's and plane's layer is defined or empty.

## Writer
`modelspace`: all of them. `current` and `selected`: the layers and nodes the written objects name, the annotations whose anchors are all written, the pane's planes and references; no drawings. The clipboard keeps its own fragment.

## Reader: one insert, one history step
Same `land` path as paste; all mutations in one emit, definitions before the objects that name them.

| Part | Rule |
| --- | --- |
| layer | same name in the document: join it, the document's colour, material, hidden and locked stay; else create (the file's id if free, else new) |
| group node | always new id; elements remapped |
| annotation | new id; anchors remapped to the new object ids, layer remapped; an anchor on an object that is not in the file keeps its point and drops the object id |
| construction plane | new id, layer remapped |
| reference | appended per model definition with new ids (`replace-references` of old plus new) |
| drawing | new child id, genesis from the snapshot, `create-drawing` |

Into an empty document the result equals the source field by field, ids aside.

## What cannot be carried
One notice `cad.import.partly-carried` (en/de) with counts: joined layers whose settings differed, anchors that lost their object, references or drawings the target pane cannot hold. No count, no notice.

## Laws
Fixture document that has every part; export → import into an empty document and into a filled one, twice in a row; field-by-field comparison modulo the id map; a Python reader of the file (counts, names, settings) as the third party; undo and redo remove and restore all parts at once.

## Not yet read
What the STEP and OBJ writers drop (to be listed in `io.md`).

## 500 objects
By reading only: the failure `import-media advanced 4096 publication units without moving its ladder` comes from the framework's publication stall watch (`TYPED_OPERATION_STALL_FAULT_CEILING`, witness = stage, ownership flags, publication progress). It ends the one operation with a fault page (`interactive-job.publication-stalled`), it does not trap the editor; CAD declares no notice for that code, so what the user reads is the shell's default (not checked). The message's `waiting on …` suffix names the owner and was not recorded. Next step: run a 500-object OBJ through the picker law (`cad_editor_json_import` driver) natively and read it.
