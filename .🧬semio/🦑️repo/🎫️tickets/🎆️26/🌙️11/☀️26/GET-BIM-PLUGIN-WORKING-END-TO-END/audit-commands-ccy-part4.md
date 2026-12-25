# 🔎️ Editor command audit, part 4 (ccy, 44 commands)

Read-only audit of the BIM editor commands listed in `audit-commands-ccy-list-4.txt`. Source root for every proof: `/Users/ueli/.frz/ccy/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/`. Paths below are relative to that root; `🦀️.rs` names are the on-disk names. `🗣️terminology/...` files hold the EN/DE labels, `📋️manifest/🦀️.rs` the arguments, menus (`ACTION_CATEGORIES`, `ARTIFACT_COMMAND_CATEGORIES`) and keybindings (`COMMAND_KEYBINDINGS`), `🦀️.rs` (root) the command table.

Criteria: (a) menu, shortcut or palette, arguments as real choices; (b) EN and DE label and description, no English left in German; (c) undo entry; (d) clear message on refusal; (e) same words for the same thing.

Checked without a gap: all 44 commands are in a menu category (`ACTION_CATEGORIES` or `ARTIFACT_COMMAND_CATEGORIES`); every refusal code used by the 44 bodies has a notice in `📢️fault-notices/🦀️.rs`; import commands (`importIssues`, `importDxfModel`) emit undoable mutations through their stream; the shortcuts stated in the descriptions of the other commands match `COMMAND_KEYBINDINGS` and `GESTURE_KEYBINDINGS`.

| command | criterion | what is wrong | file:line proof |
|---|---|---|---|
| setGraphic | (a) | `field` and `scope` are free text, but the code accepts a closed set: field = hidden, halftone, line_weight, line_style, pattern, colour, order; scope = element, category, filter | `📋️manifest/🦀️.rs:55`; `🎮️commands/🎨️view-graphics/🦀️.rs:102-109`, `:119-122` |
| viewTemplate | (a) | `op` (create, apply, set, delete) and `field` (name, scale, detail, phase, top, cut_height, bottom) are free text | `📋️manifest/🦀️.rs:56`; `🎮️commands/🎨️view-graphics/🦀️.rs:217`, `:239-245` |
| viewFilter | (a) | `op` (create, set, delete) and `field` (name, categories, rules) are free text | `📋️manifest/🦀️.rs:57`; `🎮️commands/🎨️view-graphics/🦀️.rs:280`, `:288-294` |
| drawingStyle | (a) | `kind` (line, object, pens), `op` and `field` are free text; the code matches a closed set | `📋️manifest/🦀️.rs:58`; `🎮️commands/🎨️view-graphics/🦀️.rs:313`, `:321`, `:336` |
| viewClash | (a) | `mode` is free text; only zoom, isolate, both and clear are accepted, anything else is refused as unknown | `📋️manifest/🦀️.rs:69`; `🎮️commands/🤝️coordinate/🦀️.rs:135-146` |
| editTemplate | (a) | `op` (add, remove, up, down) and `field` (name, kind, unit, description, required, minimum, maximum, allowed) are free text | `📋️manifest/🦀️.rs:75`; `🎮️commands/🧮️edit-template/🦀️.rs:45-62`, `:72`, `:84` |
| editClassification | (a) | `op` (add, retitle, reparent, remove) is free text | `📋️manifest/🦀️.rs:76`; `🎮️commands/📚️edit-classification/🦀️.rs:34-44`, `:56` |
| removeProperty | (a) | `pset` and `property` are free text that must match an existing name exactly; the names present on the elements are never offered | `📋️manifest/🦀️.rs:67`; `🎮️commands/🗃️remove-property/🦀️.rs:24` |
| engagementSubmit | (a) | no palette entry (pointer commands are kept out of the palette) and no keyboard shortcut; it is reachable only through the Enter of the entry field | `📋️manifest/🦀️.rs:214`; `🧵️gestures/🦀️.rs:36`, `:39` (keybindings hold only escape and enter for canvasCommitDraft); `🎛️chrome/🦀️.rs:159` |
| pinElements | (d) | when every element is already pinned with the same reason the command returns an empty emit; no fault or notice is emitted | `🎮️commands/📌️pin-elements/🦀️.rs:18`, `:57-58` |
| unpinElements | (d) | when none of the elements is pinned it returns an empty emit; no fault or notice | `🎮️commands/📌️pin-elements/🦀️.rs:18`, `:64-65` (compare `🎮️commands/🤝️wall-joins/🦀️.rs:63`, which refuses with `bim.join.unchanged`) |
| setProperty | (d) | an unchanged value yields an empty emit, no message | `🎮️commands/🧾️set-property/🦀️.rs:51` (compare `🎮️commands/🤝️wall-joins/🦀️.rs:63`) |
| setClassification | (d) | an unchanged code yields an empty emit, no message | `🎮️commands/🗂️set-classification/🦀️.rs:37-40` |
| applyTemplate | (d) | no change yields an empty emit, no message | `🎮️commands/🧰️apply-template/🦀️.rs:42` |
| applyConditions | (d) | when every target already has the source conditions it returns an empty emit, no message | `🎮️commands/🌡️conditions/🦀️.rs:73-74` |
| clearConditions | (d) | when no target has conditions it returns an empty emit, no message | `🎮️commands/🌡️conditions/🦀️.rs:82-83` |
| placeElements | (d) | when the typed point equals the current reference point it returns an empty emit, no message | `🎮️commands/📍️place-elements/🦀️.rs:42-43` |
| captureViewpoint | (d) | when the viewpoint is unchanged it returns an empty emit, no message | `🎮️commands/🤝️coordinate/🦀️.rs:191-192` |
| attachWalls | (b) | EN label "Attach to Roof" and DE "An Dach anbinden" name only a roof, but the description says roof, slab or ceiling | `🗣️terminology/⚠️fault-and-utility-labels/🦀️.rs:507-508` |
| attachWallBases | (e) | title case differs: "Attach Base To Slab" capitalises "To", while the sibling "Move to Storey Above" does not | `🗣️terminology/🎮️command-and-argument-labels/🦀️.rs:245` vs `:267` |
| setGraphic | (e) | the halftone setting is "Halbton" in its DE description but "gerastert" (halftone) in the halftone command, which is the same display | `🗣️terminology/🎮️command-and-argument-labels/🦀️.rs:418` vs `:421-422` |
| setGraphic | (e) | label wording differs for the same view scope: "Set Graphics in View" vs "Hide in This View" and "Halftone in This View" | `🗣️terminology/🎮️command-and-argument-labels/🦀️.rs:417` vs `:419`, `:421` |
| placeElements | (e) | DE label says "Elemente platzieren" but its own DE description says "Bauteile", the word every other element command uses | `🗣️terminology/🎮️command-and-argument-labels/🦀️.rs:277` vs `:278` |
| newFromTemplate | (b), (e) | DE description keeps the English key name "Mod+Alt+N"; the EN notation "Mod+" differs from "Ctrl/Cmd+" in hideInView, and DE hideInView uses "Strg/Befehl" | `🗣️terminology/🎮️command-and-argument-labels/🦀️.rs:341` vs `:420` |
| loadTypes | (b), (e) | DE description keeps "Mod+Alt+L", the English key name | `🗣️terminology/🎮️command-and-argument-labels/🦀️.rs:343` |
| importDxfModel | (b), (e) | DE description keeps "Mod+Alt+I", the English key name | `🗣️terminology/🎮️command-and-argument-labels/🦀️.rs:365` |
| applyConditions | (e) | description does not state the shortcut that `COMMAND_KEYBINDINGS` binds (shift+h); sibling commands state theirs | `🗣️terminology/🔍️review-and-schedule-labels/🦀️.rs:469`; `📋️manifest/🦀️.rs:148` |
| clearConditions | (e) | description does not state the shortcut that `COMMAND_KEYBINDINGS` binds (alt+h) | `🗣️terminology/🔍️review-and-schedule-labels/🦀️.rs:471`; `📋️manifest/🦀️.rs:148` |

Commands checked: 44. Gap rows: 28, covering 23 distinct commands (setGraphic has three rows; placeElements, applyConditions and clearConditions have two each).
