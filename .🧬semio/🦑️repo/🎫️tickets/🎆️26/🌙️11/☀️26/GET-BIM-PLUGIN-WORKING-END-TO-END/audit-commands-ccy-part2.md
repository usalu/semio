# 🔍️ Editor command audit, part 2: gaps

Scope: the 45 commands in `audit-commands-ccy-list-2.txt`, in the BIM editor subset `✳️any`.
Paths below are relative to the editor root `~/.frz/ccy/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/`.
Labels are in `🗣️terminology/…`, shortened to `🗣️…`. Manifest is `📋️manifest/🦀️.rs`, utilities are `🪛️utilities/🦀️.rs`, command table is `🦀️.rs`.

| command | criterion | what is wrong | file:line proof |
|---|---|---|---|
| setOverride | (a) | The parameter `name` is a free-text field, although the parameters of the component's family are known in the model (`family_parameters`). The user has to type an internal name. | `📋️manifest/🦀️.rs:54`; `🎮️commands/🎚️set-override/🦀️.rs:27` |
| searchFamilies | (a) | The `category` is a free-text field. The handler compares it with the lower-cased Debug name of the enum, so only internal names such as `wall` match, and no choice is offered. | `📋️manifest/🦀️.rs:53`; `🎮️commands/🪑️browse-families/🦀️.rs:85-86` |
| armSplitWall | (e) | Palette label is Title Case, ribbon label of the same utility is sentence case. | `🗣️…/🎮️command-and-argument-labels/🦀️.rs:166` vs `🗣️…/⚠️fault-and-utility-labels/🦀️.rs:379` ("Split wall") |
| armSlabWalls | (e) | Title Case "Slab From Walls Tool" vs sentence case "Slab from walls". | `🗣️…/🎮️command-and-argument-labels/🦀️.rs:160` vs `🗣️…/⚠️fault-and-utility-labels/🦀️.rs:364` |
| armCeilingSpace | (e) | Title Case "Ceiling From Space Tool" vs sentence case "Ceiling from space". | `🗣️…/🎮️command-and-argument-labels/🦀️.rs:164` vs `🗣️…/⚠️fault-and-utility-labels/🦀️.rs:366` |
| armArrayRadial | (e) | Title Case "Radial Array Tool" vs sentence case "Radial array". | `🗣️…/🎮️command-and-argument-labels/🦀️.rs:174` vs `🗣️…/⚠️fault-and-utility-labels/🦀️.rs:383` |
| armDimensionAngle | (e) | Title Case "Angular Dimension Tool" vs sentence case "Angular dimension". | `🗣️…/🎮️command-and-argument-labels/🦀️.rs:73` vs `🗣️…/⚠️fault-and-utility-labels/🦀️.rs:399` |
| armSplit | (e) | Title Case "Split Beam Or Slab Tool" vs sentence case "Split beam or slab". | `🗣️…/🎮️command-and-argument-labels/🦀️.rs:184` vs `🗣️…/⚠️fault-and-utility-labels/🦀️.rs:393` |
| armOffset | (e) | Same tool, different words: "Offset Tool" / "Versatzwerkzeug" in the palette, "Offset wall" / "Wand versetzen" in the ribbon. | `🗣️…/🎮️command-and-argument-labels/🦀️.rs:176` vs `🗣️…/⚠️fault-and-utility-labels/🦀️.rs:384` |
| armTrim | (e) | Same tool, different words: "Trim Tool" / "Kürzen-Werkzeug" vs "Trim wall" / "Wand kürzen". | `🗣️…/🎮️command-and-argument-labels/🦀️.rs:178` vs `🗣️…/⚠️fault-and-utility-labels/🦀️.rs:385` |
| armExtend | (e) | Same tool, different words: "Extend Tool" / "Verlängern-Werkzeug" vs "Extend wall" / "Wand verlängern". | `🗣️…/🎮️command-and-argument-labels/🦀️.rs:180` vs `🗣️…/⚠️fault-and-utility-labels/🦀️.rs:386` |
| armCopy | (e) | Same tool, different words: "Copy Tool" / "Kopierwerkzeug" vs "Copy" / "Kopieren". | `🗣️…/🎮️command-and-argument-labels/🦀️.rs:168` vs `🗣️…/⚠️fault-and-utility-labels/🦀️.rs:380` |
| armMirror, gestureMirror | (e) | Two different commands have the same English palette label "Mirror Tool". The arm places mirrored copies, the gesture mirrors the ghost. The German labels also differ ("Spiegelwerkzeug" / "Werkzeug spiegeln"). | `🗣️…/🎮️command-and-argument-labels/🦀️.rs:170` and `:393` |
| armDimensionAngle | (b) | German describe says "im angesprochenen Fenster"; all other arm describes say "im adressierten Fenster". | `🗣️…/🎮️command-and-argument-labels/🦀️.rs:74` vs `:187` |
| armComponent | (b) | German describe keeps the English key name "Escape" (`bis Escape`), while the same text translates "Backspace" as "Rücktaste" (`gesture-back`, line 404). | `🗣️…/🎮️command-and-argument-labels/🦀️.rs:136` |
| armRoute | (b) | German describe keeps the English key names "Enter" and "Escape" ("Enter schreibt das Element", "Escape bricht ab"). | `🗣️…/🎮️command-and-argument-labels/🦀️.rs:138` |
| armOpening, armStair, armRailing, armRamp, armComponent, armRoute, armSpace, armGrid, armMeasure, armMove, armRotate, armSlabWalls, armFoundation, armTerrainPoint, armBuildingPad, armScopeBox, armRevisionCloud, armCeiling, armCeilingSpace, armSplitWall, armCopy, armMirror, armArray, armArrayRadial, armOffset, armTrim, armExtend, armAlign, armSplit, armDimension, armDimensionAngle (31 commands) | (e) | The English label says "Tool" (e.g. "Opening Tool"), the English describe says "utility" (e.g. "Arms the opening utility"). The German side uses "Werkzeug" in both. | `🗣️…/🎮️command-and-argument-labels/🦀️.rs:127-128` (representative; the pattern holds for all 31 rows in that file) |
| armMove, armRotate | (e) | The same tool sits in two menu groups: the ribbon groups it under "select", the command category puts it under "transform". | `🪛️utilities/🦀️.rs:57-58` vs `📋️manifest/🦀️.rs:141` |
