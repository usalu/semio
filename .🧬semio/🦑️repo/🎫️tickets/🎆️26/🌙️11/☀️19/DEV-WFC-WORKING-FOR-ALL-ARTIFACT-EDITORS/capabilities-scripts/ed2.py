exec(open(__file__.replace('ed2.py','ed.py')).read().split('# ============ wfc2d')[0])
base('🧱️grid3d')
E='🦀️.rs'; M='📦️packages/🦀️rust/🪞️mirror/🦀️.rs'; G='🎭️modes/✏️edit/🪟️windows/🧱️grid/🦀️.rs'; I='📌️panels/🔍️inspection/🦀️.rs'
before(M,'        #[path = "../../../🪟️window/🦀️.rs"]\n','''        #[path = "../../../👯️duplicate-tile/🦀️.rs"]
        pub mod duplicate_tile;
        #[path = "../../../🔀️reroll-seed/🦀️.rs"]
        pub mod reroll_seed;
''')
after(E,'    DeleteTile { id: String },\n','    #[dsl(key = "duplicate-tile")]\n    DuplicateTile { id: String },\n    #[dsl(key = "reroll-seed")]\n    RerollSeed,\n')
after(E,'        "delete-tile" => Ok(Grid3dEditorCommand::DeleteTile { id: text("id").ok_or_else(|| missing("id"))? }),\n','        "duplicate-tile" => Ok(Grid3dEditorCommand::DuplicateTile { id: text("id").unwrap_or_default() }),\n        "reroll-seed" => Ok(Grid3dEditorCommand::RerollSeed),\n')
after(E,'        Grid3dEditorCommand::DeleteTile { id } => delete_tile(id.clone()),\n','''        Grid3dEditorCommand::RerollSeed => change_seed(crate::editor::grid3d::reroll_seed::next_seed(document.seed)),
        Grid3dEditorCommand::DuplicateTile { id } => {
            use crate::editor::grid3d::duplicate_tile::{duplicate_tile, DuplicateRefusal};
            let id = if id.is_empty() { selected.iter().rev().find_map(|target| target.strip_prefix("tile:")).unwrap_or_default() } else { id };
            let rows = duplicate_tile(document, id).map_err(|refusal| match refusal {
                DuplicateRefusal::Unknown => coded_fault("wfc.grid3d.tile.unknown", format!("No tile with id \\"{id}\\" exists.")),
                DuplicateRefusal::LinkedMesh => coded_fault("wfc.grid3d.tile.linked-mesh", format!("Tile \\"{id}\\" uses a linked mesh, which only one tile may name.")),
            })?;
            return Ok(Emit::mutations(rows));
        }
''')
after(E,'    "delete-tile",\n','    "duplicate-tile",\n    "reroll-seed",\n')
after(E,'    artifact_route("delete-tile"),\n','    artifact_route("duplicate-tile"),\n    artifact_route("reroll-seed"),\n')
after(E,'            Grid3dEditorCommand::DeleteTile { .. } => "delete-tile",\n','            Grid3dEditorCommand::DuplicateTile { .. } => "duplicate-tile",\n            Grid3dEditorCommand::RerollSeed => "reroll-seed",\n')
rep(E,'"select-right", "select-left", "select-up", "select-down", "select-back", "select-front", "extend-right"','"duplicate-tile", "reroll-seed", "select-right", "select-left", "select-up", "select-down", "select-back", "select-front", "extend-right"',1)
rep(E,'.keybinding("shift+k", "keep-preview");','.keybinding("shift+k", "keep-preview").keybinding("shift+d", "duplicate-tile").keybinding("shift+r", "reroll-seed");')
before(E,'        .action_describe("change-tile-weight"','''        .action_describe("duplicate-tile", semio_ui_locale::LocalizedLabel::native("Adds a copy of one block tile with the same mesh, colour, weight and rules under a new id and label, as one undo step; the copy may stand wherever the original may.", "Fügt eine Kopie einer Blockkachel mit gleichem Netz, gleicher Farbe, Gewichtung und Regeln unter neuer Id und Bezeichnung hinzu, in einem rückgängig machbaren Schritt; die Kopie darf überall stehen, wo das Original stehen darf."))
        .action_describe("reroll-seed", semio_ui_locale::LocalizedLabel::native("Replaces the random seed with the next one, so the next solve gives a different result; the same starting seed always yields the same next seed.", "Ersetzt den Startwert durch den nächsten, sodass die nächste Lösung anders ausfällt; aus demselben Startwert folgt immer derselbe nächste."))
''')
after(E,'            ("wfc.grid3d.tile.unknown", LocalizedLabel::native("This tile does not exist.", "Diese Kachel existiert nicht.")),\n','            ("wfc.grid3d.tile.linked-mesh", LocalizedLabel::native("This tile uses a linked mesh, which only one tile may name, so it cannot be duplicated; change its shape first.", "Diese Kachel nutzt ein verknüpftes Netz, das nur eine Kachel nennen darf, und lässt sich nicht duplizieren; zuerst die Form ändern.")),\n')
after(G,'        CommandDefinition::bounded_catalog("delete-tile", LocalizedLabel::native("Delete Tile", "Kachel löschen"), "document", ActionKind::Mutation),\n','        CommandDefinition::bounded_catalog("duplicate-tile", LocalizedLabel::native("Duplicate Tile", "Kachel duplizieren"), "document", ActionKind::Mutation),\n        CommandDefinition::bounded_catalog("reroll-seed", LocalizedLabel::native("Re-roll Seed", "Startwert neu würfeln"), "document", ActionKind::Mutation),\n')
before(G,'        "change-tile-weight" => vec![','        "duplicate-tile" => vec![ActionArgDef::text("id", LocalizedLabel::native("Tile (empty: selected tile)", "Kachel (leer: ausgewählte Kachel)"))],\n')
before(I,'    rows.push(Row::new("delete", facts.text("Tile", "Kachel"), cost)','    rows.push(Row::new("duplicate", facts.text("Tile", "Kachel"), "").button("run", facts.text("Duplicate tile", "Kachel duplizieren"), "duplicate-tile", vec![("id", Arg::Text(tile.id.clone()))]));\n')
after(I,'        Row::new("seed", facts.text("Seed", "Startwert"), "").with(Control::Number { value: document.seed as f64, command: "change-seed", args: vec![("field", Arg::Text("seed".into()))] }),\n','        Row::new("reroll", facts.text("Seed", "Startwert"), "").button("run", facts.text("Re-roll seed", "Startwert neu würfeln"), "reroll-seed", Vec::new()),\n')
