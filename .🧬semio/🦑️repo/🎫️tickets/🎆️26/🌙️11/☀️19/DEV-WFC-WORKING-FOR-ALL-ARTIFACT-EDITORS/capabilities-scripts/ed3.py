exec(open(__file__.replace('ed3.py','ed.py')).read().split('# ============ wfc2d')[0])
base('🧊️3d')
E='🦀️.rs'; M='📦️packages/🦀️rust/🪞️mirror/🦀️.rs'; V='🎛️command-vocabulary/🦀️.rs'; G='🔗️graph-view-and-editor/🦀️.rs'; R='🧵️retained-commands/🦀️.rs'; I='📌️panels/🔍️inspection/🦀️.rs'
after(M,'        pub use semio_s_artifact_wfc_3d_inferences::neighbourhood;\n','''        #[path = "../../../👯️duplicate-tile/🦀️.rs"]
        pub mod duplicate_tile;
        #[path = "../../../🔀️reroll-seed/🦀️.rs"]
        pub mod reroll_seed;
''')
after(V,'    DeleteTile { id: String },\n','    #[dsl(key = "duplicate-tile")]\n    DuplicateTile { id: String },\n    #[dsl(key = "reroll-seed")]\n    RerollSeed {},\n')
after(V,'        Wfc3dEditorCommand::DeleteTile { .. } => "delete-tile",\n','        Wfc3dEditorCommand::DuplicateTile { .. } => "duplicate-tile",\n        Wfc3dEditorCommand::RerollSeed {} => "reroll-seed",\n')
after(R,'    "delete-tile",\n','    "duplicate-tile",\n    "reroll-seed",\n')
after(R,'    artifact_route("delete-tile"),\n','    artifact_route("duplicate-tile"),\n    artifact_route("reroll-seed"),\n')
rep(G,'"create-tile", "delete-tile", "change-tile-weight"','"create-tile", "delete-tile", "duplicate-tile", "reroll-seed", "change-tile-weight"')
after(G,'            "delete-tile" => Ok(Wfc3dEditorCommand::DeleteTile { id: need_text("id")? }),\n','            "duplicate-tile" => Ok(Wfc3dEditorCommand::DuplicateTile { id: text("id").unwrap_or_default() }),\n            "reroll-seed" => Ok(Wfc3dEditorCommand::RerollSeed {}),\n')
after(G,'            Wfc3dEditorCommand::DeleteTile { id } => delete_tile(id.clone()),\n','''            Wfc3dEditorCommand::RerollSeed {} => change_seed(crate::editor::wfc3d::reroll_seed::next_seed(document.seed)),
            Wfc3dEditorCommand::DuplicateTile { id } => {
                use crate::editor::wfc3d::duplicate_tile::{duplicate_tile, DuplicateRefusal};
                let id = if id.is_empty() { scope.selected.iter().rev().find_map(|target| target.strip_prefix("tile:")).unwrap_or_default() } else { id };
                let rows = duplicate_tile(document, id).map_err(|refusal| {
                    let (code, message) = match refusal {
                        DuplicateRefusal::Unknown => ("wfc3d.tile.unknown", format!("No tile with id \\"{id}\\" exists.")),
                        DuplicateRefusal::LinkedMesh => ("wfc3d.tile.linked-mesh", format!("Tile \\"{id}\\" uses a linked mesh, which only one tile may name.")),
                    };
                    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), message)
                })?;
                return Ok(Emit::mutations(rows));
            }
''')
after(G,'            ("wfc3d.tile.unknown-pin", LocalizedLabel::native("This pin does not exist.", "Diese angeheftete Kachel existiert nicht.")),\n','''            ("wfc3d.tile.unknown", LocalizedLabel::native("This tile does not exist. Name a tile or select one.", "Diese Kachel existiert nicht. Eine Kachel nennen oder auswählen.")),
            ("wfc3d.tile.linked-mesh", LocalizedLabel::native("This tile uses a linked mesh, which only one tile may name, so it cannot be duplicated; give it a shape first.", "Diese Kachel nutzt ein verknüpftes Netz, das nur eine Kachel nennen darf, und lässt sich nicht duplizieren; zuerst eine Form setzen.")),
''')
after(E,'        .keybinding("shift+c", "select-connected")\n','        .keybinding("shift+d", "duplicate-tile")\n        .keybinding("shift+r", "reroll-seed")\n')
after(E,'        .command(wfc3d_command("delete-tile", "Delete Tile", "Kachel löschen", ActionKind::Mutation))\n','        .command(wfc3d_command("duplicate-tile", "Duplicate Tile", "Kachel duplizieren", ActionKind::Mutation))\n        .command(wfc3d_command("reroll-seed", "Re-roll Seed", "Startwert neu würfeln", ActionKind::Mutation))\n')
after(E,'        .action_interactive_job("delete-tile", semio_framework::InteractiveJobClassification::Migrated)\n','        .action_interactive_job("duplicate-tile", semio_framework::InteractiveJobClassification::Migrated)\n        .action_interactive_job("reroll-seed", semio_framework::InteractiveJobClassification::Migrated)\n')
after(E,'        .command_args("delete-tile", vec![ActionArgDef::text("id", LocalizedLabel::native("Id", "Id")).required()])\n','        .command_args("duplicate-tile", vec![ActionArgDef::text("id", LocalizedLabel::native("Tile (empty: selected tile)", "Kachel (leer: ausgewählte Kachel)"))])\n')
before(E,'        .action_describe("change-tile-weight"','''        .action_describe("duplicate-tile", LocalizedLabel::native("Adds a copy of one tile with the same shape, colour, weight and rules under a new id and label, as one undo step; the copy may stand wherever the original may.", "Fügt eine Kopie einer Kachel mit gleicher Form, Farbe, Gewichtung und Regeln unter neuer Id und Bezeichnung hinzu, in einem rückgängig machbaren Schritt; die Kopie darf überall stehen, wo das Original stehen darf."))
        .action_describe("reroll-seed", LocalizedLabel::native("Replaces the random seed with the next one, so the next solve gives a different result; the same starting seed always yields the same next seed.", "Ersetzt den Startwert durch den nächsten, sodass die nächste Lösung anders ausfällt; aus demselben Startwert folgt immer derselbe nächste."))
''')
before(I,'    fields.push(Row::new("delete", facts.text("Tile", "Kachel"), tile.id.clone())','    fields.push(Row::new("duplicate", facts.text("Tile", "Kachel"), tile.id.clone()).button("run", facts.text("Duplicate tile", "Kachel duplizieren"), "duplicate-tile", vec![("id", Arg::Text(tile.id.clone()))]));\n')
rep('🟦️.ts','  "delete-tile",\n','  "delete-tile",\n  "duplicate-tile",\n  "reroll-seed",\n')
