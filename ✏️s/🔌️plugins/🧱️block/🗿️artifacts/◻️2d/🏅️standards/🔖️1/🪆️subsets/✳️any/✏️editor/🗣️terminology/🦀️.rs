//! 🗣️ Block 2D play app — the single `app_labels!` block plus the locale resolver every taxonomy node
//! reaches for.

//#region 🔖️Labels
semio_ui_locale::app_labels! {
    /// 🗣️ Complete UI label set for the block-2d app; one field per label makes every locale×terminology combination compile-checked.
    pub struct Block2dLabels {
        window_board: native_en "Node Kind", native_de "Knotenart", reuse_en "Node Kind", reuse_de "Knotenart";
        name: native_en "Name", native_de "Name", reuse_en "Name", reuse_de "Name";
        label: native_en "Label", native_de "Bezeichnung", reuse_en "Label", reuse_de "Bezeichnung";
        variant: native_en "Variant", native_de "Variante", reuse_en "Variant", reuse_de "Variante";
        description: native_en "Description", native_de "Beschreibung", reuse_en "Description", reuse_de "Beschreibung";
        handle_kinds: native_en "Handle Kinds", native_de "Griffarten", reuse_en "Handle Kinds", reuse_de "Griffarten";
        handles: native_en "Handles", native_de "Griffe", reuse_en "Handles", reuse_de "Griffe";
        no_handle_kinds: native_en "(no handle kinds)", native_de "(keine Griffarten)", reuse_en "(no handle kinds)", reuse_de "(keine Griffarten)";
        no_handles: native_en "(no handles)", native_de "(keine Griffe)", reuse_en "(no handles)", reuse_de "(keine Griffe)";
        summary: native_en "Node kind", native_de "Knotenart", reuse_en "Node kind", reuse_de "Knotenart";
        selection: native_en "Selection", native_de "Auswahl", reuse_en "Selection", reuse_de "Auswahl";
        shape: native_en "Shape", native_de "Form", reuse_en "Shape", reuse_de "Form";
        circle: native_en "Circle", native_de "Kreis", reuse_en "Circle", reuse_de "Kreis";
        rectangle: native_en "Rectangle", native_de "Rechteck", reuse_en "Rectangle", reuse_de "Rechteck";
        radius: native_en "Radius", native_de "Radius", reuse_en "Radius", reuse_de "Radius";
        width: native_en "Width", native_de "Breite", reuse_en "Width", reuse_de "Breite";
        height: native_en "Height", native_de "Höhe", reuse_en "Height", reuse_de "Höhe";
        color: native_en "Colour", native_de "Farbe", reuse_en "Colour", reuse_de "Farbe";
        icon_kind: native_en "Shape icon", native_de "Formsymbol", reuse_en "Shape icon", reuse_de "Formsymbol";
        icon: native_en "Icon", native_de "Symbol", reuse_en "Icon", reuse_de "Symbol";
        unit: native_en "Unit", native_de "Einheit", reuse_en "Unit", reuse_de "Einheit";
        document_description: native_en "Document description", native_de "Dokumentbeschreibung", reuse_en "Document description", reuse_de "Dokumentbeschreibung";
        kind: native_en "Handle kind", native_de "Griffart", reuse_en "Handle kind", reuse_de "Griffart";
        angle: native_en "Angle (degrees)", native_de "Winkel (Grad)", reuse_en "Angle (degrees)", reuse_de "Winkel (Grad)";
        distance: native_en "Distance from centre", native_de "Abstand zur Mitte", reuse_en "Distance from centre", reuse_de "Abstand zur Mitte";
        wire_kind: native_en "Default wire kind", native_de "Standard-Leitungsart", reuse_en "Default wire kind", reuse_de "Standard-Leitungsart";
        rules: native_en "Compatibility rules", native_de "Kompatibilitätsregeln", reuse_en "Compatibility rules", reuse_de "Kompatibilitätsregeln";
        source: native_en "Source", native_de "Quelle", reuse_en "Source", reuse_de "Quelle";
        target: native_en "Target", native_de "Ziel", reuse_en "Target", reuse_de "Ziel";
        attributes: native_en "Attributes", native_de "Attribute", reuse_en "Attributes", reuse_de "Attribute";
        key: native_en "Key", native_de "Schlüssel", reuse_en "Key", reuse_de "Schlüssel";
        value: native_en "Value", native_de "Wert", reuse_en "Value", reuse_de "Wert";
        authors: native_en "Authors", native_de "Autoren", reuse_en "Authors", reuse_de "Autoren";
        email: native_en "E-mail", native_de "E-Mail", reuse_en "E-mail", reuse_de "E-Mail";
        add_handle: native_en "Add handle", native_de "Griff hinzufügen", reuse_en "Add handle", reuse_de "Griff hinzufügen";
        add_handle_kind: native_en "Add handle kind", native_de "Griffart hinzufügen", reuse_en "Add handle kind", reuse_de "Griffart hinzufügen";
        add_rule: native_en "Add compatibility rule", native_de "Kompatibilitätsregel hinzufügen", reuse_en "Add compatibility rule", reuse_de "Kompatibilitätsregel hinzufügen";
        add_attribute: native_en "Add attribute", native_de "Attribut hinzufügen", reuse_en "Add attribute", reuse_de "Attribut hinzufügen";
        add_author: native_en "Add author", native_de "Autor hinzufügen", reuse_en "Add author", reuse_de "Autor hinzufügen";
        remove: native_en "Remove", native_de "Entfernen", reuse_en "Remove", reuse_de "Entfernen";
        duplicate: native_en "Duplicate", native_de "Duplizieren", reuse_en "Duplicate", reuse_de "Duplizieren";
        delete: native_en "Delete", native_de "Löschen", reuse_en "Delete", reuse_de "Löschen";
        copy: native_en "Copy", native_de "Kopieren", reuse_en "Copy", reuse_de "Kopieren";
        cut: native_en "Cut", native_de "Ausschneiden", reuse_en "Cut", reuse_de "Ausschneiden";
        paste: native_en "Paste", native_de "Einfügen", reuse_en "Paste", reuse_de "Einfügen";
        change_kind: native_en "Change handle kind", native_de "Griffart ändern", reuse_en "Change handle kind", reuse_de "Griffart ändern";
        connect_kinds: native_en "Add compatibility rule", native_de "Kompatibilitätsregel hinzufügen", reuse_en "Add compatibility rule", reuse_de "Kompatibilitätsregel hinzufügen";
        empty_handles: native_en "This block has no handles yet.", native_de "Dieser Block hat noch keine Griffe.", reuse_en "This block has no handles yet.", reuse_de "Dieser Block hat noch keine Griffe.";
    }
}

/// 🗣️ Resolves the active label set from the shared view state.
pub fn block2d_labels(view_state: &semio_plugin::ViewModel) -> &'static Block2dLabels {
    semio_plugin::resolve_labels::<Block2dLabels>(view_state)
}
//#endregion 🔖️Labels

