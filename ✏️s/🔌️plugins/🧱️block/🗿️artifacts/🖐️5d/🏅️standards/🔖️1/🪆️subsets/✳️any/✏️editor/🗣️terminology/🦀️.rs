//! 🗣️ Block 5D play app — the single `app_labels!` block plus the locale resolver every taxonomy node
//! reaches for.

//#region 🔖️Labels
semio_ui_locale::app_labels! {
    /// 🗣️ Complete UI label set for the block-5d app; one field per label makes every locale×terminology combination compile-checked.
    pub struct Block5dLabels {
        window_board: native_en "Plan", native_de "Grundriss", reuse_en "Plan", reuse_de "Grundriss";
        window_world: native_en "World", native_de "Welt", reuse_en "World", reuse_de "Welt";
        name: native_en "Name", native_de "Name", reuse_en "Name", reuse_de "Name";
        label: native_en "Label", native_de "Bezeichnung", reuse_en "Label", reuse_de "Bezeichnung";
        grip_kinds: native_en "Grip Kinds", native_de "Griffarten", reuse_en "Grip Kinds", reuse_de "Griffarten";
        grips: native_en "Grips", native_de "Griffe", reuse_en "Grips", reuse_de "Griffe";
        no_grip_kinds: native_en "(no grip kinds)", native_de "(keine Griffarten)", reuse_en "(no grip kinds)", reuse_de "(keine Griffarten)";
        add_grip_kind: native_en "Add Grip Kind", native_de "Griffart hinzufügen", reuse_en "Add Grip Kind", reuse_de "Griffart hinzufügen";
        import_mesh: native_en "Import mesh…", native_de "Netz importieren…", reuse_en "Import mesh…", reuse_de "Netz importieren…";
        import_file: native_en "Import block file…", native_de "Blockdatei importieren…", reuse_en "Import block file…", reuse_de "Blockdatei importieren…";
        export_file: native_en "Export mesh or block file…", native_de "Netz oder Blockdatei exportieren…", reuse_en "Export mesh or block file…", reuse_de "Netz oder Blockdatei exportieren…";
        more_formats: native_en "More formats", native_de "Weitere Formate", reuse_en "More formats", reuse_de "Weitere Formate";
        more_kinds: native_en "More kinds", native_de "Weitere Arten", reuse_en "More kinds", reuse_de "Weitere Arten";
        copy: native_en "Copy", native_de "Kopieren", reuse_en "Copy", reuse_de "Kopieren";
        cut: native_en "Cut", native_de "Ausschneiden", reuse_en "Cut", reuse_de "Ausschneiden";
        paste: native_en "Paste", native_de "Einfügen", reuse_en "Paste", reuse_de "Einfügen";
        kind: native_en "Kind", native_de "Art", reuse_en "Kind", reuse_de "Art";
        focus: native_en "Focus selection", native_de "Auswahl fokussieren", reuse_en "Focus selection", reuse_de "Auswahl fokussieren";
        frame_grips: native_en "Frame all grips", native_de "Alle Griffe einrahmen", reuse_en "Frame all grips", reuse_de "Alle Griffe einrahmen";
        delete_grip: native_en "Delete grip", native_de "Griff löschen", reuse_en "Delete grip", reuse_de "Griff löschen";
        delete_grips: native_en "Delete grips", native_de "Griffe löschen", reuse_en "Delete grips", reuse_de "Griffe löschen";
        delete_grip_kind: native_en "Delete grip kind and its grips", native_de "Griffart samt Griffen löschen", reuse_en "Delete grip kind and its grips", reuse_de "Griffart samt Griffen löschen";
        delete_grip_kinds: native_en "Delete grip kinds and their grips", native_de "Griffarten samt Griffen löschen", reuse_en "Delete grip kinds and their grips", reuse_de "Griffarten samt Griffen löschen";
        delete_representation: native_en "Delete representation", native_de "Darstellung löschen", reuse_en "Delete representation", reuse_de "Darstellung löschen";
        delete_representations: native_en "Delete representations", native_de "Darstellungen löschen", reuse_en "Delete representations", reuse_de "Darstellungen löschen";
        delete_entries: native_en "Delete entries", native_de "Einträge löschen", reuse_en "Delete entries", reuse_de "Einträge löschen";
        no_grips: native_en "(no grips)", native_de "(keine Griffe)", reuse_en "(no grips)", reuse_de "(keine Griffe)";
        summary: native_en "Part kind", native_de "Teilart", reuse_en "Part kind", reuse_de "Teilart";
        empty_block: native_en "This block is empty.", native_de "Dieser Block ist leer.", reuse_en "This block is empty.", reuse_de "Dieser Block ist leer.";
        load_example: native_en "Load an example", native_de "Beispiel laden", reuse_en "Load an example", reuse_de "Beispiel laden";
        open_file: native_en "Open a file", native_de "Datei öffnen", reuse_en "Open a file", reuse_de "Datei öffnen";
        add_grip: native_en "Add Grip", native_de "Griff hinzufügen", reuse_en "Add Grip", reuse_de "Griff hinzufügen";
        add_representation: native_en "Add Representation", native_de "Darstellung hinzufügen", reuse_en "Add Representation", reuse_de "Darstellung hinzufügen";
        add_rule: native_en "Add compatibility rule", native_de "Kompatibilitätsregel hinzufügen", reuse_en "Add compatibility rule", reuse_de "Kompatibilitätsregel hinzufügen";
        add_attribute: native_en "Add Attribute", native_de "Attribut hinzufügen", reuse_en "Add Attribute", reuse_de "Attribut hinzufügen";
        add_author: native_en "Add Author", native_de "Autor hinzufügen", reuse_en "Add Author", reuse_de "Autor hinzufügen";
        details: native_en "Details", native_de "Details", reuse_en "Details", reuse_de "Details";
        selection: native_en "Selection", native_de "Auswahl", reuse_en "Selection", reuse_de "Auswahl";
        representations: native_en "Representations", native_de "Darstellungen", reuse_en "Representations", reuse_de "Darstellungen";
        rules: native_en "Compatibility Rules", native_de "Kompatibilitätsregeln", reuse_en "Compatibility Rules", reuse_de "Kompatibilitätsregeln";
        attributes: native_en "Attributes", native_de "Attribute", reuse_en "Attributes", reuse_de "Attribute";
        authors: native_en "Authors", native_de "Autoren", reuse_en "Authors", reuse_de "Autoren";
        variant: native_en "Variant", native_de "Variante", reuse_en "Variant", reuse_de "Variante";
        description: native_en "Description", native_de "Beschreibung", reuse_en "Description", reuse_de "Beschreibung";
        unit: native_en "Unit", native_de "Einheit", reuse_en "Unit", reuse_de "Einheit";
        icon: native_en "Icon", native_de "Symbol", reuse_en "Icon", reuse_de "Symbol";
        shape: native_en "Shape", native_de "Form", reuse_en "Shape", reuse_de "Form";
        circle: native_en "Circle", native_de "Kreis", reuse_en "Circle", reuse_de "Kreis";
        rectangle: native_en "Rectangle", native_de "Rechteck", reuse_en "Rectangle", reuse_de "Rechteck";
        radius: native_en "Radius", native_de "Radius", reuse_en "Radius", reuse_de "Radius";
        width: native_en "Width", native_de "Breite", reuse_en "Width", reuse_de "Breite";
        height: native_en "Height", native_de "Höhe", reuse_en "Height", reuse_de "Höhe";
        color: native_en "Colour", native_de "Farbe", reuse_en "Colour", reuse_de "Farbe";
        scale: native_en "Scale (x, y, z)", native_de "Skalierung (x, y, z)", reuse_en "Scale (x, y, z)", reuse_de "Skalierung (x, y, z)";
        note: native_en "Document note", native_de "Dokumentnotiz", reuse_en "Document note", reuse_de "Dokumentnotiz";
        grip: native_en "Grip", native_de "Griff", reuse_en "Grip", reuse_de "Griff";
        grip_kind: native_en "Grip Kind", native_de "Griffart", reuse_en "Grip Kind", reuse_de "Griffart";
        angle: native_en "Angle (degrees)", native_de "Winkel (Grad)", reuse_en "Angle (degrees)", reuse_de "Winkel (Grad)";
        plan_radius: native_en "Plan distance", native_de "Abstand im Grundriss", reuse_en "Plan distance", reuse_de "Abstand im Grundriss";
        position: native_en "Position (x, y, z)", native_de "Position (x, y, z)", reuse_en "Position (x, y, z)", reuse_de "Position (x, y, z)";
        direction: native_en "Direction (x, y, z)", native_de "Richtung (x, y, z)", reuse_en "Direction (x, y, z)", reuse_de "Richtung (x, y, z)";
        rope_kind: native_en "Default rope kind", native_de "Standard-Seilart", reuse_en "Default rope kind", reuse_de "Standard-Seilart";
        mesh: native_en "Mesh address", native_de "Netzadresse", reuse_en "Mesh address", reuse_de "Netzadresse";
        lod: native_en "Level of detail", native_de "Detailstufe", reuse_en "Level of detail", reuse_de "Detailstufe";
        tags: native_en "Tags", native_de "Tags", reuse_en "Tags", reuse_de "Tags";
        add_tag: native_en "Add tag", native_de "Tag hinzufügen", reuse_en "Add tag", reuse_de "Tag hinzufügen";
        source: native_en "From", native_de "Von", reuse_en "From", reuse_de "Von";
        target: native_en "To", native_de "Nach", reuse_en "To", reuse_de "Nach";
        both_ways: native_en "Both ways", native_de "Beidseitig", reuse_en "Both ways", reuse_de "Beidseitig";
        yes: native_en "Yes", native_de "Ja", reuse_en "Yes", reuse_de "Ja";
        no: native_en "No", native_de "Nein", reuse_en "No", reuse_de "Nein";
        key: native_en "Key", native_de "Schlüssel", reuse_en "Key", reuse_de "Schlüssel";
        value: native_en "Value", native_de "Wert", reuse_en "Value", reuse_de "Wert";
        email: native_en "E-mail", native_de "E-Mail", reuse_en "E-mail", reuse_de "E-Mail";
        duplicate: native_en "Duplicate", native_de "Duplizieren", reuse_en "Duplicate", reuse_de "Duplizieren";
        delete: native_en "Delete", native_de "Löschen", reuse_en "Delete", reuse_de "Löschen";
        embedded: native_en "Embedded mesh", native_de "Eingebettetes Netz", reuse_en "Embedded mesh", reuse_de "Eingebettetes Netz";
    }
}

/// 🗣️ Resolves the active label set from the shared view state.
pub fn block5d_labels(view_state: &semio_plugin::ViewModel) -> &'static Block5dLabels {
    semio_plugin::resolve_labels::<Block5dLabels>(view_state)
}
//#endregion 🔖️Labels

