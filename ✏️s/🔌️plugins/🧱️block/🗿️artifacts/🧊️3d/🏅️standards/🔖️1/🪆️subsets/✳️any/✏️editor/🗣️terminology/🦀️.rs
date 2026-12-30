//! 🗣️ Block 3D play app — the single `app_labels!` block plus the locale resolvers every taxonomy node
//! reaches for.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🔖️Labels
// 🗣️ Complete UI label set for the block3d-play app; one field per label makes every locale
// combination compile-checked. No separate reuse-terminology concept, so reuse repeats native.
semio_ui_locale::app_labels! {
    pub struct Block3dLabels {
        window_world: native_en "Object Kind", native_de "Objektart", reuse_en "Object Kind", reuse_de "Objektart";
        name: native_en "Name", native_de "Name", reuse_en "Name", reuse_de "Name";
        label: native_en "Label", native_de "Bezeichnung", reuse_en "Label", reuse_de "Bezeichnung";
        representation: native_en "Representation", native_de "Darstellung", reuse_en "Representation", reuse_de "Darstellung";
        representations: native_en "Representations", native_de "Darstellungen", reuse_en "Representations", reuse_de "Darstellungen";
        vortex_kinds: native_en "Vortex Kinds", native_de "Wirbelarten", reuse_en "Vortex Kinds", reuse_de "Wirbelarten";
        vortices: native_en "Vortices", native_de "Wirbel", reuse_en "Vortices", reuse_de "Wirbel";
        no_representations: native_en "(no representations)", native_de "(keine Darstellungen)", reuse_en "(no representations)", reuse_de "(keine Darstellungen)";
        no_vortices: native_en "(no vortices)", native_de "(keine Wirbel)", reuse_en "(no vortices)", reuse_de "(keine Wirbel)";
        summary: native_en "Object kind", native_de "Objektart", reuse_en "Object kind", reuse_de "Objektart";
        arrangement: native_en "Arrangement", native_de "Anordnung", reuse_en "Arrangement", reuse_de "Anordnung";
        spacing: native_en "Spacing", native_de "Abstand", reuse_en "Spacing", reuse_de "Abstand";
        brush: native_en "Surface brush", native_de "Flächenpinsel", reuse_en "Surface brush", reuse_de "Flächenpinsel";
        brush_radius: native_en "Radius", native_de "Radius", reuse_en "Radius", reuse_de "Radius";
        flip_normal: native_en "Flip normal", native_de "Normale umkehren", reuse_en "Flip normal", reuse_de "Normale umkehren";
        custom_representations: native_en "Custom selection", native_de "Benutzerdefinierte Auswahl", reuse_en "Custom selection", reuse_de "Benutzerdefinierte Auswahl";
        selection: native_en "Selection", native_de "Auswahl", reuse_en "Selection", reuse_de "Auswahl";
        selected_count: native_en "Selected", native_de "Ausgewählt", reuse_en "Selected", reuse_de "Ausgewählt";
        kind: native_en "Kind", native_de "Art", reuse_en "Kind", reuse_de "Art";
        kind_color: native_en "Kind colour", native_de "Farbe der Art", reuse_en "Kind colour", reuse_de "Farbe der Art";
        radius: native_en "Radius", native_de "Radius", reuse_en "Radius", reuse_de "Radius";
        position_x: native_en "Position X", native_de "Position X", reuse_en "Position X", reuse_de "Position X";
        position_y: native_en "Position Y", native_de "Position Y", reuse_en "Position Y", reuse_de "Position Y";
        position_z: native_en "Position Z", native_de "Position Z", reuse_en "Position Z", reuse_de "Position Z";
        direction_x: native_en "Direction X", native_de "Richtung X", reuse_en "Direction X", reuse_de "Richtung X";
        direction_y: native_en "Direction Y", native_de "Richtung Y", reuse_en "Direction Y", reuse_de "Richtung Y";
        direction_z: native_en "Direction Z", native_de "Richtung Z", reuse_en "Direction Z", reuse_de "Richtung Z";
        lod: native_en "Level of detail", native_de "Detailstufe", reuse_en "Level of detail", reuse_de "Detailstufe";
        description: native_en "Description", native_de "Beschreibung", reuse_en "Description", reuse_de "Beschreibung";
        mesh: native_en "Mesh", native_de "Netz", reuse_en "Mesh", reuse_de "Netz";
        add_vortex: native_en "Add vortex", native_de "Wirbel hinzufügen", reuse_en "Add vortex", reuse_de "Wirbel hinzufügen";
        add_vortex_kind: native_en "Add vortex kind", native_de "Wirbelart hinzufügen", reuse_en "Add vortex kind", reuse_de "Wirbelart hinzufügen";
        add_representation: native_en "Add representation", native_de "Darstellung hinzufügen", reuse_en "Add representation", reuse_de "Darstellung hinzufügen";
        duplicate: native_en "Duplicate", native_de "Duplizieren", reuse_en "Duplicate", reuse_de "Duplizieren";
        delete: native_en "Delete", native_de "Löschen", reuse_en "Delete", reuse_de "Löschen";
        flip_direction: native_en "Flip direction", native_de "Richtung umkehren", reuse_en "Flip direction", reuse_de "Richtung umkehren";
        more_formats: native_en "More formats", native_de "Weitere Formate", reuse_en "More formats", reuse_de "Weitere Formate";
        delete_vortex: native_en "Delete vortex", native_de "Wirbel löschen", reuse_en "Delete vortex", reuse_de "Wirbel löschen";
        delete_vortices: native_en "Delete vortices", native_de "Wirbel löschen", reuse_en "Delete vortices", reuse_de "Wirbel löschen";
        delete_representation: native_en "Delete representation", native_de "Darstellung löschen", reuse_en "Delete representation", reuse_de "Darstellung löschen";
        delete_representations: native_en "Delete representations", native_de "Darstellungen löschen", reuse_en "Delete representations", reuse_de "Darstellungen löschen";
        delete_entries: native_en "Delete entries", native_de "Einträge löschen", reuse_en "Delete entries", reuse_de "Einträge löschen";
        more_kinds: native_en "More kinds", native_de "Weitere Arten", reuse_en "More kinds", reuse_de "Weitere Arten";
        import_mesh: native_en "Import mesh…", native_de "Netz importieren…", reuse_en "Import mesh…", reuse_de "Netz importieren…";
        import_file: native_en "Import block file…", native_de "Blockdatei importieren…", reuse_en "Import block file…", reuse_de "Blockdatei importieren…";
        export_file: native_en "Export mesh or block file…", native_de "Netz oder Blockdatei exportieren…", reuse_en "Export mesh or block file…", reuse_de "Netz oder Blockdatei exportieren…";
        kind_name: native_en "Kind name", native_de "Name der Art", reuse_en "Kind name", reuse_de "Name der Art";
        kind_label: native_en "Kind label", native_de "Bezeichnung der Art", reuse_en "Kind label", reuse_de "Bezeichnung der Art";
        kind_cable: native_en "Cable kind", native_de "Kabelart", reuse_en "Cable kind", reuse_de "Kabelart";
        variant: native_en "Variant", native_de "Variante", reuse_en "Variant", reuse_de "Variante";
        details: native_en "Details", native_de "Details", reuse_en "Details", reuse_de "Details";
        metadata: native_en "Metadata", native_de "Metadaten", reuse_en "Metadata", reuse_de "Metadaten";
        tag: native_en "Tag", native_de "Tag", reuse_en "Tag", reuse_de "Tag";
        add_tag: native_en "Add tag", native_de "Tag hinzufügen", reuse_en "Add tag", reuse_de "Tag hinzufügen";
        author: native_en "Author", native_de "Autor", reuse_en "Author", reuse_de "Autor";
        add_author: native_en "Add author (Name <email>)", native_de "Autor hinzufügen (Name <E-Mail>)", reuse_en "Add author (Name <email>)", reuse_de "Autor hinzufügen (Name <E-Mail>)";
        attribute: native_en "Attribute", native_de "Attribut", reuse_en "Attribute", reuse_de "Attribut";
        add_attribute: native_en "Add attribute (key=value)", native_de "Attribut hinzufügen (Schlüssel=Wert)", reuse_en "Add attribute (key=value)", reuse_de "Attribut hinzufügen (Schlüssel=Wert)";
        rule: native_en "Compatibility", native_de "Kompatibilität", reuse_en "Compatibility", reuse_de "Kompatibilität";
        add_rule: native_en "Add compatibility (a > b, a <> b)", native_de "Kompatibilität hinzufügen (a > b, a <> b)", reuse_en "Add compatibility (a > b, a <> b)", reuse_de "Kompatibilität hinzufügen (a > b, a <> b)";
        meta_description: native_en "Meta description", native_de "Metabeschreibung", reuse_en "Meta description", reuse_de "Metabeschreibung";
        focus: native_en "Focus selection", native_de "Auswahl fokussieren", reuse_en "Focus selection", reuse_de "Auswahl fokussieren";
        show_all: native_en "All representations", native_de "Alle Darstellungen", reuse_en "All representations", reuse_de "Alle Darstellungen";
    }
}

/// 🗣️ Resolves the active `Block3dLabels` cell from the shared view state.
pub fn block3d_labels(view_state: &semio_plugin::ViewModel) -> &'static Block3dLabels {
    semio_plugin::resolve_labels::<Block3dLabels>(view_state)
}
//#endregion 🔖️Labels

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
