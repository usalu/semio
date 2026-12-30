import os
ROOT=os.path.expanduser('~/.cache/semio-wfc/tree2/✏️s/🔌️plugins/🀄️wfc/🗿️artifacts')
BASE=None
def base(a):
    global BASE
    BASE=ROOT+'/'+a+'/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/'
def rep(f,old,new,count=1):
    p=BASE+f
    t=open(p,encoding='utf-8').read()
    n=t.count(old)
    assert n==count,(f,old[:80],n)
    open(p,'w',encoding='utf-8').write(t.replace(old,new))
def after(f,old,add,count=1): rep(f,old,old+add,count)
def before(f,old,add,count=1): rep(f,old,add+old,count)

# ============ wfc2d ============
base('◻️2d')
E='🦀️.rs'; C='🧾️command-enum-and-retained-routes/🦀️.rs'; D='🧭️dispatch-and-artifact-editor/🦀️.rs'; A='🚀️editor-assembly/🦀️.rs'; I='📌️panels/🔍️inspection/🦀️.rs'
after(E,'#[path = "✋️manual-collapse/🦀️.rs"]\npub mod manual_collapse;\n','''
#[path = "👯️duplicate-tile/🦀️.rs"]
pub mod duplicate_tile;

#[path = "🔀️reroll-seed/🦀️.rs"]
pub mod reroll_seed;
''')
after(C,'    DeleteTile { id: String },\n','    #[dsl(key = "duplicate-tile")]\n    DuplicateTile { id: String },\n    #[dsl(key = "reroll-seed")]\n    RerollSeed {},\n')
after(C,'        Wfc2dEditorCommand::DeleteTile { .. } => "delete-tile",\n','        Wfc2dEditorCommand::DuplicateTile { .. } => "duplicate-tile",\n        Wfc2dEditorCommand::RerollSeed {} => "reroll-seed",\n')
after(C,'    "delete-tile",\n','    "duplicate-tile",\n    "reroll-seed",\n')
after(C,'    artifact_route("delete-tile"),\n','    artifact_route("duplicate-tile"),\n    artifact_route("reroll-seed"),\n')
before(D,'        Wfc2dEditorCommand::ChangeSeed { seed } => change_seed(*seed),\n','''        Wfc2dEditorCommand::RerollSeed {} => change_seed(super::reroll_seed::next_seed(document.seed)),
        Wfc2dEditorCommand::DuplicateTile { id } => {
            require_tile(document, id)?;
            let rows = super::duplicate_tile::duplicate_tile(document, id).map_err(|_| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc2d.tile.unknown-tile"), format!("this document declares no tile '{id}'")))?;
            return Ok(Emit::mutations(rows));
        }
''')
rep(D,'        Wfc2dEditorCommand::DeleteTile { id } => wfc2d_fill(id, tile(0)),\n','        Wfc2dEditorCommand::DeleteTile { id } | Wfc2dEditorCommand::DuplicateTile { id } => wfc2d_fill(id, tile(0)),\n')
after(D,'            "delete-tile" => Wfc2dEditorCommand::DeleteTile { id: arg_string(args, "id") },\n','            "duplicate-tile" => Wfc2dEditorCommand::DuplicateTile { id: arg_string(args, "id") },\n            "reroll-seed" => Wfc2dEditorCommand::RerollSeed {},\n')
rep(D,'"create-tile", "delete-tile", "change-tile-weight"','"create-tile", "delete-tile", "duplicate-tile", "reroll-seed", "change-tile-weight"')
after(A,'        .keybinding("shift+c", "select-connected")\n','        .keybinding("shift+d", "duplicate-tile")\n        .keybinding("shift+r", "reroll-seed")\n')
after(A,'        .action_destructive("delete-tile")\n','''        .command(wfc2d_command("duplicate-tile", "Duplicate Tile", "Kachel duplizieren", ActionKind::Mutation))
        .command(wfc2d_command("reroll-seed", "Re-roll Seed", "Startwert neu würfeln", ActionKind::Mutation))
''')
after(A,'        .command_args("delete-tile", vec![wfc2d_id_arg("id", "Tile (blank: selected row)", "Kachel (leer: gewählte Zeile)")])\n','        .command_args("duplicate-tile", vec![wfc2d_id_arg("id", "Tile (blank: selected row)", "Kachel (leer: gewählte Zeile)")])\n')
before(A,'        .action_describe("change-tile-weight"','''        .action_describe("duplicate-tile", LocalizedLabel::native("Adds a copy of one tile with the same look, weight and rules under a new id and label, as one undo step; the copy may stand wherever the original may.", "Fügt eine Kopie einer Kachel mit gleichem Aussehen, Gewicht und Regeln unter neuer Id und Bezeichnung hinzu, in einem rückgängig machbaren Schritt; die Kopie darf überall stehen, wo das Original stehen darf."))
        .action_describe("reroll-seed", LocalizedLabel::native("Replaces the random seed with the next one, so the next solve gives a different result; the same starting seed always yields the same next seed.", "Ersetzt den Startwert durch den nächsten, sodass die nächste Lösung anders ausfällt; aus demselben Startwert folgt immer derselbe nächste."))
''')
after(I,'        button("tile.delete", word(locale, "Delete tile", "Kachel löschen"), "delete-tile", vec![("id", text(&tile.id)?)])?,\n','        button("tile.duplicate", word(locale, "Duplicate tile", "Kachel duplizieren"), "duplicate-tile", vec![("id", text(&tile.id)?)])?,\n')
after(I,'        field("seed", word(locale, "Seed", "Startwert"), ui::InputKind::Number, document.seed.to_string(), "change-seed", Vec::new(), "seed")?,\n','        button("reroll", word(locale, "Re-roll seed", "Startwert neu würfeln"), "reroll-seed", Vec::new())?,\n')
rep('🟦️.ts','  "delete-tile",\n','  "delete-tile",\n  "duplicate-tile",\n  "reroll-seed",\n')
