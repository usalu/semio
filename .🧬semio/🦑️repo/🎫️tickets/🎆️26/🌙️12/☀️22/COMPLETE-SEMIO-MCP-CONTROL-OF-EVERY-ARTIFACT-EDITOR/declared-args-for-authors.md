# Wanted declarations where this session did not write

EN / DE labels in brackets. `?` = optional.

## nest (authors working; 2d and 3d)
| Commands | Declare |
|---|---|
| compact, duplicate, unplace, pin, unpin, mirror | `keys?` text list (Placements (blank: selection) / Platzierungen (leer: Auswahl)); confirm the blank fallback |
| import-document | `file_drop` for the accepted types (gives `file`), plus `payload` text required, `name?` |
| load-step-next/previous/all | nothing: `value` is only meaningful for set-load-step |

## remodel (authors working)
| Command | Declare |
|---|---|
| alignScale | `distance` (exists); `value` is an alias |
| alignTool | `tool` text required (Alignment Tool / Ausrichtwerkzeug), options from the tool list |
| alignUnit | `unit` select, default `m` (Unit / Einheit) |
| applyPreset, faceSelection, setDisplayMode, setReportTable, exportModel | `value` is an alias of preset / verb / display / table / format; add `display` to setDisplayMode |
| setInspection, setMeshEdit | `field` text required (Setting / Einstellung), `value` text required (Value / Wert), field as a select |
| relocateTargetVolume | `after` object required: position vector3, scale vector3, quaternion vector4 (Placement / Lage) |
| worldPick, worldToolPick | host: pointer pick |
| setFrameCursor | `streamId?` text; `frameIndex` exists |
| playFrames | `playback?` integer (Playback / Wiedergabe) |
| importModelFile | `file_drop`, `payload` required, `name?` |

## trinity (not touched)
importGraph `name`; rewriting setParameter `commit`: for its owner.

## Manifests where view differs from live-next (take into `.cache/live-tree/view`)
| Manifest | Command | Declare |
|---|---|---|
| gis gismap `✏️editor/🧾️manifest` | focusFeature | `featureId` text required (Feature / Objekt); `featureKind?` text default `position` (Feature Kind / Objektart) |
| shooting `✏️editor/📋️manifest` | setShotSection | `shot_ids?` text list (Shots (blank: selection) / Aufnahmen (leer: Auswahl)) |
| shooting | setCamera | `camera` as `ActionArgDef::shared("camera.orbit")`, or host if only the viewport sends it |
| cad `✏️editor/🧭️app-manifest` | addLayer | `name?` text (Layer Name / Ebenenname) |
| cad | setDislocateOption | `pressed?` toggle (On (omit to switch) / Ein (weglassen zum Umschalten)) |
| cad | patchAnnotation | `delta?` number (Change By / Ändern um) |
| cad | setReferenceSelection | `modelDefinitionId?` text (Model / Modell), `referenceId?` text (Reference / Referenz); blank clears |
| cad | setProjectionParam | `field` text required (Parameter / Parameter), `value` any required (Value / Wert) |
