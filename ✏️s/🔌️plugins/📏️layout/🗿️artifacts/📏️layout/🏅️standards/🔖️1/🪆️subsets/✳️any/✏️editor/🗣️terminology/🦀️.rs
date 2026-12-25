//! 🗣️ Layout play app — the single `app_labels!` block plus the locale resolvers every taxonomy node
//! reaches for. Deliberately ONE block for the whole app (never split per window/panel): the macro's
//! value is that every locale×terminology combination is compile-checked in one place.

use semio_s_artifact_layout_layout_editor_commands::cards::{self, CardLabel};
use semio_ui_locale::LabelText;

//#region 🔖️Labels
semio_ui_locale::app_labels! {
    /// 🗣️ Complete UI label set for the layout app; one field per label makes every locale combination compile-checked.
    pub struct LayoutLabels {
        artifact: native_en "Artifact", native_de "Artefakt", reuse_en "Artifact", reuse_de "Artefakt";
        spreads: native_en "Spreads", native_de "Doppelseiten", reuse_en "Spreads", reuse_de "Doppelseiten";
        frames: native_en "Frames", native_de "Rahmen", reuse_en "Frames", reuse_de "Rahmen";
        selected: native_en "Selected", native_de "Ausgewählt", reuse_en "Selected", reuse_de "Ausgewählt";
        parent_pages: native_en "Parent Pages", native_de "Musterseiten", reuse_en "Parent Pages", reuse_de "Musterseiten";
        layers: native_en "Layers", native_de "Ebenen", reuse_en "Layers", reuse_de "Ebenen";
        stories: native_en "Stories", native_de "Textflüsse", reuse_en "Stories", reuse_de "Textflüsse";
        links: native_en "Links", native_de "Verknüpfungen", reuse_en "Links", reuse_de "Verknüpfungen";
        styles: native_en "Styles", native_de "Formate", reuse_en "Styles", reuse_de "Formate";
        groups: native_en "Groups", native_de "Gruppen", reuse_en "Groups", reuse_de "Gruppen";
        group_word: native_en "Group", native_de "Gruppe", reuse_en "Group", reuse_de "Gruppe";
        drop_here: native_en "Drop catalogue items here", native_de "Katalogelemente hier ablegen", reuse_en "Drop catalogue items here", reuse_de "Katalogelemente hier ablegen";
        catalogue_page: native_en "Page", native_de "Seite", reuse_en "Page", reuse_de "Seite";
        catalogue_linked_assets: native_en "Linked Files", native_de "Verknüpfte Dateien", reuse_en "Linked Files", reuse_de "Verknüpfte Dateien";
        kind_rect: native_en "Rectangle", native_de "Rechteck", reuse_en "Rectangle", reuse_de "Rechteck";
        kind_text: native_en "Text Frame", native_de "Textrahmen", reuse_en "Text Frame", reuse_de "Textrahmen";
        kind_image: native_en "Image Frame", native_de "Bildrahmen", reuse_en "Image Frame", reuse_de "Bildrahmen";
        copy_document_drawing: native_en "Use Document Drawing", native_de "Dokumentzeichnung übernehmen", reuse_en "Use Document Drawing", reuse_de "Dokumentzeichnung übernehmen";
        drawing_copy_unavailable: native_en "Copying a Drawing requires creating a separate Drawing source.", native_de "Zum Kopieren einer Zeichnung muss eine eigene Zeichnungsquelle erstellt werden.", reuse_en "Copying a Drawing requires creating a separate Drawing source.", reuse_de "Zum Kopieren einer Zeichnung muss eine eigene Zeichnungsquelle erstellt werden.";
        clear_page_drawing: native_en "Clear Page Drawing", native_de "Seitenzeichnung entfernen", reuse_en "Clear Page Drawing", reuse_de "Seitenzeichnung entfernen";
        create_page_drawing: native_en "Create Page Drawing", native_de "Seitenzeichnung anlegen", reuse_en "Create Page Drawing", reuse_de "Seitenzeichnung anlegen";
        rotation: native_en "Rotation", native_de "Drehung", reuse_en "Rotation", reuse_de "Drehung";
        print_target: native_en "Print Target", native_de "Druckziel", reuse_en "Print Target", reuse_de "Druckziel";
        data_fields: native_en "Data Fields", native_de "Datenfelder", reuse_en "Data Fields", reuse_de "Datenfelder";
        group_document: native_en "Document", native_de "Dokument", reuse_en "Document", reuse_de "Dokument";
        inspection: native_en "Inspection", native_de "Inspektion", reuse_en "Inspection", reuse_de "Inspektion";
        schema: native_en "Schema", native_de "Schema", reuse_en "Schema", reuse_de "Schema";
        name: native_en "Name", native_de "Name", reuse_en "Name", reuse_de "Name";
        pages: native_en "Pages", native_de "Seiten", reuse_en "Pages", reuse_de "Seiten";
        active_page: native_en "Active Page", native_de "Aktive Seite", reuse_en "Active Page", reuse_de "Aktive Seite";
        id: native_en "ID", native_de "ID", reuse_en "ID", reuse_de "ID";
        width: native_en "Width", native_de "Breite", reuse_en "Width", reuse_de "Breite";
        height: native_en "Height", native_de "Höhe", reuse_en "Height", reuse_de "Höhe";
        margin_top: native_en "Margin Top", native_de "Rand oben", reuse_en "Margin Top", reuse_de "Rand oben";
        margin_right: native_en "Margin Right", native_de "Rand rechts", reuse_en "Margin Right", reuse_de "Rand rechts";
        margin_bottom: native_en "Margin Bottom", native_de "Rand unten", reuse_en "Margin Bottom", reuse_de "Rand unten";
        margin_left: native_en "Margin Left", native_de "Rand links", reuse_en "Margin Left", reuse_de "Rand links";
        page_format: native_en "Format", native_de "Format", reuse_en "Format", reuse_de "Format";
        orientation: native_en "Orientation", native_de "Ausrichtung", reuse_en "Orientation", reuse_de "Ausrichtung";
        portrait: native_en "Portrait", native_de "Hochformat", reuse_en "Portrait", reuse_de "Hochformat";
        landscape: native_en "Landscape", native_de "Querformat", reuse_en "Landscape", reuse_de "Querformat";
        format_square: native_en "Square", native_de "Quadrat", reuse_en "Square", reuse_de "Quadrat";
        format_custom: native_en "Custom", native_de "Benutzerdefiniert", reuse_en "Custom", reuse_de "Benutzerdefiniert";
        format_slide: native_en "16:9 Slide", native_de "16:9-Folie", reuse_en "16:9 Slide", reuse_de "16:9-Folie";
        find_panel: native_en "Find and Replace", native_de "Suchen und Ersetzen", reuse_en "Find and Replace", reuse_de "Suchen und Ersetzen";
        find_query: native_en "Find", native_de "Suchen", reuse_en "Find", reuse_de "Suchen";
        find_replacement: native_en "Replace with", native_de "Ersetzen durch", reuse_en "Replace with", reuse_de "Ersetzen durch";
        match_case: native_en "Match case", native_de "Groß-/Kleinschreibung beachten", reuse_en "Match case", reuse_de "Groß-/Kleinschreibung beachten";
        whole_word: native_en "Whole word", native_de "Ganzes Wort", reuse_en "Whole word", reuse_de "Ganzes Wort";
        find_status: native_en "Matches", native_de "Treffer", reuse_en "Matches", reuse_de "Treffer";
        find_of: native_en "of", native_de "von", reuse_en "of", reuse_de "von";
        find_matches: native_en "matches", native_de "Treffer", reuse_en "matches", reuse_de "Treffer";
        find_none: native_en "No matches", native_de "Keine Treffer", reuse_en "No matches", reuse_de "Keine Treffer";
        find_previous: native_en "Previous", native_de "Rückwärts suchen", reuse_en "Previous", reuse_de "Rückwärts suchen";
        find_next: native_en "Next", native_de "Weitersuchen", reuse_en "Next", reuse_de "Weitersuchen";
        replace_one: native_en "Replace", native_de "Ersetzen", reuse_en "Replace", reuse_de "Ersetzen";
        replace_all: native_en "Replace All", native_de "Alle ersetzen", reuse_en "Replace All", reuse_de "Alle ersetzen";
        gutter: native_en "Gutter", native_de "Spaltenabstand", reuse_en "Gutter", reuse_de "Spaltenabstand";
        columns: native_en "Columns", native_de "Spalten", reuse_en "Columns", reuse_de "Spalten";
        page: native_en "Page", native_de "Seite", reuse_en "Page", reuse_de "Seite";
        kind: native_en "Kind", native_de "Art", reuse_en "Kind", reuse_de "Art";
        x: native_en "X", native_de "X", reuse_en "X", reuse_de "X";
        y: native_en "Y", native_de "Y", reuse_en "Y", reuse_de "Y";
        fill: native_en "Fill", native_de "Füllung", reuse_en "Fill", reuse_de "Füllung";
        stroke: native_en "Stroke", native_de "Kontur", reuse_en "Stroke", reuse_de "Kontur";
        story: native_en "Story", native_de "Textfluss", reuse_en "Story", reuse_de "Textfluss";
        wrap_mode: native_en "Wrap Mode", native_de "Textumfluss", reuse_en "Wrap Mode", reuse_de "Textumfluss";
        wrap_none: native_en "None", native_de "Ohne", reuse_en "None", reuse_de "Ohne";
        wrap_box: native_en "Bounding Box", native_de "Begrenzungsrahmen", reuse_en "Bounding Box", reuse_de "Begrenzungsrahmen";
        wrap_contour: native_en "Outline", native_de "Umriss", reuse_en "Outline", reuse_de "Umriss";
        link_path: native_en "Link Path", native_de "Verknüpfungspfad", reuse_en "Link Path", reuse_de "Verknüpfungspfad";
        link_width: native_en "Pixel Width", native_de "Pixelbreite", reuse_en "Pixel Width", reuse_de "Pixelbreite";
        link_height: native_en "Pixel Height", native_de "Pixelhöhe", reuse_en "Pixel Height", reuse_de "Pixelhöhe";
        dpi: native_en "Resolution", native_de "Auflösung", reuse_en "Resolution", reuse_de "Auflösung";
        color_profile: native_en "Color Profile", native_de "Farbprofil", reuse_en "Color Profile", reuse_de "Farbprofil";
        group_page: native_en "Page", native_de "Seite", reuse_en "Page", reuse_de "Seite";
        group_frame: native_en "Frame", native_de "Rahmen", reuse_en "Frame", reuse_de "Rahmen";
        selection_not_found: native_en "Selection not found in document.", native_de "Auswahl im Dokument nicht gefunden.", reuse_en "Selection not found in document.", reuse_de "Auswahl im Dokument nicht gefunden.";
        language: native_en "en", native_de "de", reuse_en "en", reuse_de "de";
        kind_card: native_en "Card", native_de "Karte", reuse_en "Card", reuse_de "Karte";
        asset: native_en "Linked file", native_de "Verknüpfte Datei", reuse_en "Linked file", reuse_de "Verknüpfte Datei";
        card_kind_unknown: native_en "Unknown card kind", native_de "Unbekannte Kartenart", reuse_en "Unknown card kind", reuse_de "Unbekannte Kartenart";
        preflight_card_kind_unknown: native_en "Card {} has the unknown kind {}", native_de "Karte {} hat die unbekannte Art {}", reuse_en "Card {} has the unknown kind {}", reuse_de "Karte {} hat die unbekannte Art {}";
        preflight_card_field_invalid: native_en "Card {} has an invalid value: {}", native_de "Karte {} hat einen ungültigen Wert: {}", reuse_en "Card {} has an invalid value: {}", reuse_de "Karte {} hat einen ungültigen Wert: {}";
        preflight_card_issue: native_en "{}: {}", native_de "{}: {}", reuse_en "{}: {}", reuse_de "{}: {}";
        preflight: native_en "Preflight", native_de "Preflight", reuse_en "Preflight", reuse_de "Preflight";
        no_issues: native_en "No issues", native_de "Keine Probleme", reuse_en "No issues", reuse_de "Keine Probleme";
        window_blueprint: native_en "Blueprint", native_de "Entwurf", reuse_en "Blueprint", reuse_de "Entwurf";
        window_preview: native_en "Preview", native_de "Vorschau", reuse_en "Preview", reuse_de "Vorschau";
        parent: native_en "parent", native_de "übergeordnet", reuse_en "parent", reuse_de "übergeordnet";
        objects: native_en "objects", native_de "Objekte", reuse_en "objects", reuse_de "Objekte";
        chars: native_en "chars", native_de "Zeichen", reuse_en "chars", reuse_de "Zeichen";
        undo: native_en "Undo", native_de "Rückgängig", reuse_en "Undo", reuse_de "Rückgängig";
        redo: native_en "Redo", native_de "Wiederholen", reuse_en "Redo", reuse_de "Wiederholen";
        frames_locked: native_en "The selected frames are locked and stay where they are.", native_de "Die ausgewählten Rahmen sind gesperrt und bleiben, wo sie sind.", reuse_en "The selected frames are locked and stay where they are.", reuse_de "Die ausgewählten Rahmen sind gesperrt und bleiben, wo sie sind.";
        frame_text: native_en "Frame text", native_de "Rahmentext", reuse_en "Frame text", reuse_de "Rahmentext";
        frames_skipped: native_en "Locked or hidden frames were left unchanged.", native_de "Gesperrte oder ausgeblendete Rahmen wurden nicht verändert.", reuse_en "Locked or hidden frames were left unchanged.", reuse_de "Gesperrte oder ausgeblendete Rahmen wurden nicht verändert.";
        page_drawing_not_copied: native_en "The page drawing was not copied.", native_de "Die Seitenzeichnung wurde nicht kopiert.", reuse_en "The page drawing was not copied.", reuse_de "Die Seitenzeichnung wurde nicht kopiert.";
        preflight_out_of_bounds: native_en "Object {} extends outside page bounds", native_de "Objekt {} liegt außerhalb der Seitengrenzen", reuse_en "Object {} extends outside page bounds", reuse_de "Objekt {} liegt außerhalb der Seitengrenzen";
        preflight_asset_missing: native_en "Linked asset missing for {}", native_de "Verknüpftes Element fehlt für {}", reuse_en "Linked asset missing for {}", reuse_de "Verknüpftes Element fehlt für {}";
        preflight_asset_modified: native_en "Linked asset modified for {}", native_de "Verknüpftes Element geändert für {}", reuse_en "Linked asset modified for {}", reuse_de "Verknüpftes Element geändert für {}";
        preflight_asset_low_resolution: native_en "Linked asset is low resolution for {}", native_de "Verknüpftes Element hat niedrige Auflösung für {}", reuse_en "Linked asset is low resolution for {}", reuse_de "Verknüpftes Element hat niedrige Auflösung für {}";
        preflight_image_empty_frame: native_en "Image frame {} has no preview", native_de "Bildrahmen {} hat keine Vorschau", reuse_en "Image frame {} has no preview", reuse_de "Bildrahmen {} hat keine Vorschau";
        preflight_text_missing_story: native_en "Text frame {} has no story", native_de "Textrahmen {} hat keinen Textfluss", reuse_en "Text frame {} has no story", reuse_de "Textrahmen {} hat keinen Textfluss";
        preflight_text_below_minimum_size: native_en "Text in {} is below minimum readable size", native_de "Text in {} ist kleiner als die Mindestlesbarkeitsgröße", reuse_en "Text in {} is below minimum readable size", reuse_de "Text in {} ist kleiner als die Mindestlesbarkeitsgröße";
        preflight_font_missing: native_en "Font {} used by {} is not available", native_de "Schriftart {} verwendet von {} ist nicht verfügbar", reuse_en "Font {} used by {} is not available", reuse_de "Schriftart {} verwendet von {} ist nicht verfügbar";
        preflight_text_overset: native_en "Text in {} overflows its frame", native_de "Text in {} läuft über den Rahmen hinaus", reuse_en "Text in {} overflows its frame", reuse_de "Text in {} läuft über den Rahmen hinaus";
        preflight_text_no_font: native_en "Characters without a font: {}", native_de "Zeichen ohne Schriftart: {}", reuse_en "Characters without a font: {}", reuse_de "Zeichen ohne Schriftart: {}";
        preflight_text_checking: native_en "Text is still being checked ({} of {} pages)", native_de "Text wird noch geprüft ({} von {} Seiten)", reuse_en "Text is still being checked ({} of {} pages)", reuse_de "Text wird noch geprüft ({} von {} Seiten)";
        preflight_text_unchecked: native_en "Text could not be checked: {}", native_de "Text konnte nicht geprüft werden: {}", reuse_en "Text could not be checked: {}", reuse_de "Text konnte nicht geprüft werden: {}";
        preflight_asset_rgb_in_print: native_en "Linked asset {} uses RGB in a print document", native_de "Verknüpftes Element {} verwendet RGB in einem Druckdokument", reuse_en "Linked asset {} uses RGB in a print document", reuse_de "Verknüpftes Element {} verwendet RGB in einem Druckdokument";
        locked: native_en "Locked", native_de "Gesperrt", reuse_en "Locked", reuse_de "Gesperrt";
        visible: native_en "Visible", native_de "Sichtbar", reuse_en "Visible", reuse_de "Sichtbar";
        baseline_grid: native_en "Baseline Grid", native_de "Grundlinienraster", reuse_en "Baseline Grid", reuse_de "Grundlinienraster";
        baseline_offset: native_en "Baseline Offset", native_de "Grundlinienversatz", reuse_en "Baseline Offset", reuse_de "Grundlinienversatz";
        snap_to_baseline: native_en "Snap to Baseline", native_de "An Grundlinie ausrichten", reuse_en "Snap to Baseline", reuse_de "An Grundlinie ausrichten";
        delete_page: native_en "Delete Page", native_de "Seite löschen", reuse_en "Delete Page", reuse_de "Seite löschen";
        move_earlier: native_en "Move Earlier", native_de "Eine Ebene nach vorne", reuse_en "Move Earlier", reuse_de "Eine Ebene nach vorne";
        move_later: native_en "Move Later", native_de "Eine Ebene nach hinten", reuse_en "Move Later", reuse_de "Eine Ebene nach hinten";
        paragraph_style: native_en "Paragraph Style", native_de "Absatzformat", reuse_en "Paragraph Style", reuse_de "Absatzformat";
        font_family: native_en "Font Family", native_de "Schriftfamilie", reuse_en "Font Family", reuse_de "Schriftfamilie";
        font_size: native_en "Font Size", native_de "Schriftgröße", reuse_en "Font Size", reuse_de "Schriftgröße";
        font_weight: native_en "Font Weight", native_de "Schriftstärke", reuse_en "Font Weight", reuse_de "Schriftstärke";
        leading: native_en "Leading", native_de "Zeilenabstand", reuse_en "Leading", reuse_de "Zeilenabstand";
        tracking: native_en "Tracking", native_de "Laufweite", reuse_en "Tracking", reuse_de "Laufweite";
        space_before: native_en "Space Before", native_de "Abstand davor", reuse_en "Space Before", reuse_de "Abstand davor";
        space_after: native_en "Space After", native_de "Abstand danach", reuse_en "Space After", reuse_de "Abstand danach";
        first_line_indent: native_en "First Line Indent", native_de "Erstzeileneinzug", reuse_en "First Line Indent", reuse_de "Erstzeileneinzug";
        left_indent: native_en "Left Indent", native_de "Einzug links", reuse_en "Left Indent", reuse_de "Einzug links";
        right_indent: native_en "Right Indent", native_de "Einzug rechts", reuse_en "Right Indent", reuse_de "Einzug rechts";
        list_kind: native_en "List", native_de "Liste", reuse_en "List", reuse_de "Liste";
        list_none: native_en "No List", native_de "Keine Liste", reuse_en "No List", reuse_de "Keine Liste";
        list_bullet: native_en "Bullets", native_de "Aufzählung", reuse_en "Bullets", reuse_de "Aufzählung";
        list_number: native_en "Numbering", native_de "Nummerierung", reuse_en "Numbering", reuse_de "Nummerierung";
        list_marker: native_en "List Marker", native_de "Listenzeichen", reuse_en "List Marker", reuse_de "Listenzeichen";
        vertical_align: native_en "Vertical Alignment", native_de "Vertikale Ausrichtung", reuse_en "Vertical Alignment", reuse_de "Vertikale Ausrichtung";
        align_top: native_en "Top", native_de "Oben", reuse_en "Top", reuse_de "Oben";
        align_middle: native_en "Middle", native_de "Mitte", reuse_en "Middle", reuse_de "Mitte";
        align_bottom: native_en "Bottom", native_de "Unten", reuse_en "Bottom", reuse_de "Unten";
        alignment: native_en "Alignment", native_de "Ausrichtung", reuse_en "Alignment", reuse_de "Ausrichtung";
        align_left: native_en "Left", native_de "Links", reuse_en "Left", reuse_de "Links";
        align_center: native_en "Center", native_de "Zentriert", reuse_en "Center", reuse_de "Zentriert";
        align_right: native_en "Right", native_de "Rechts", reuse_en "Right", reuse_de "Rechts";
        align_justify: native_en "Justify", native_de "Blocksatz", reuse_en "Justify", reuse_de "Blocksatz";
        inset_x: native_en "Inset X", native_de "Innenabstand X", reuse_en "Inset X", reuse_de "Innenabstand X";
        inset_y: native_en "Inset Y", native_de "Innenabstand Y", reuse_en "Inset Y", reuse_de "Innenabstand Y";
        inset_width: native_en "Inset Width", native_de "Innenabstand Breite", reuse_en "Inset Width", reuse_de "Innenabstand Breite";
        inset_height: native_en "Inset Height", native_de "Innenabstand Höhe", reuse_en "Inset Height", reuse_de "Innenabstand Höhe";
        thread_next: native_en "Next Frame", native_de "Nächster Rahmen", reuse_en "Next Frame", reuse_de "Nächster Rahmen";
        thread_none: native_en "None", native_de "Keiner", reuse_en "None", reuse_de "Keiner";
        group_layer: native_en "Layer", native_de "Ebene", reuse_en "Layer", reuse_de "Ebene";
        add_layer: native_en "Add Layer", native_de "Ebene hinzufügen", reuse_en "Add Layer", reuse_de "Ebene hinzufügen";
        open_source: native_en "Open", native_de "Öffnen", reuse_en "Open", reuse_de "Öffnen";
        drawing_text: native_en "Drawing Text", native_de "Zeichnungstext", reuse_en "Drawing Text", reuse_de "Zeichnungstext";
        bring_forward: native_en "Bring Forward", native_de "Eine Ebene nach vorne", reuse_en "Bring Forward", reuse_de "Eine Ebene nach vorne";
        send_backward: native_en "Send Backward", native_de "Eine Ebene nach hinten", reuse_en "Send Backward", reuse_de "Eine Ebene nach hinten";
        character_style: native_en "Character Style", native_de "Zeichenformat", reuse_en "Character Style", reuse_de "Zeichenformat";
        style_start: native_en "Style Start", native_de "Stilbeginn", reuse_en "Style Start", reuse_de "Stilbeginn";
        style_end: native_en "Style End", native_de "Stilende", reuse_en "Style End", reuse_de "Stilende";
        add_character_style: native_en "Add Character Style", native_de "Zeichenformat hinzufügen", reuse_en "Add Character Style", reuse_de "Zeichenformat hinzufügen";
        delete_character_style: native_en "Delete Character Style", native_de "Zeichenformat löschen", reuse_en "Delete Character Style", reuse_de "Zeichenformat löschen";
        italic: native_en "Italic", native_de "Kursiv", reuse_en "Italic", reuse_de "Kursiv";
        bold: native_en "Bold", native_de "Fett", reuse_en "Bold", reuse_de "Fett";
        selection_style: native_en "Selected Text Style", native_de "Format des markierten Textes", reuse_en "Selected Text Style", reuse_de "Format des markierten Textes";
        parent_page: native_en "Parent Page", native_de "Musterseite", reuse_en "Parent Page", reuse_de "Musterseite";
        spread: native_en "Spread", native_de "Doppelseite", reuse_en "Spread", reuse_de "Doppelseite";
        color: native_en "Color", native_de "Farbe", reuse_en "Color", reuse_de "Farbe";
        style_run: native_en "Style Run", native_de "Formatbereich", reuse_en "Style Run", reuse_de "Formatbereich";
        add_style_run: native_en "Add Style Run", native_de "Formatbereich hinzufügen", reuse_en "Add Style Run", reuse_de "Formatbereich hinzufügen";
        delete_style_run: native_en "Delete Style Run", native_de "Formatbereich löschen", reuse_en "Delete Style Run", reuse_de "Formatbereich löschen";
        fill_enabled: native_en "Fill Enabled", native_de "Füllung aktiv", reuse_en "Fill Enabled", reuse_de "Füllung aktiv";
        stroke_enabled: native_en "Stroke Enabled", native_de "Kontur aktiv", reuse_en "Stroke Enabled", reuse_de "Kontur aktiv";
        fill_alpha: native_en "Fill Opacity", native_de "Deckkraft der Füllung", reuse_en "Fill Opacity", reuse_de "Deckkraft der Füllung";
        stroke_alpha: native_en "Stroke Opacity", native_de "Deckkraft der Kontur", reuse_en "Stroke Opacity", reuse_de "Deckkraft der Kontur";
        create: native_en "Create", native_de "Erstellen", reuse_en "Create", reuse_de "Erstellen";
        inherit: native_en "Inherit", native_de "Erben", reuse_en "Inherit", reuse_de "Erben";
        on: native_en "On", native_de "Ein", reuse_en "On", reuse_de "Ein";
        off: native_en "Off", native_de "Aus", reuse_en "Off", reuse_de "Aus";
        opacity: native_en "Opacity", native_de "Deckkraft", reuse_en "Opacity", reuse_de "Deckkraft";
        color_enabled: native_en "Color Override", native_de "Farbe überschreiben", reuse_en "Color Override", reuse_de "Farbe überschreiben";
        add_paragraph_style: native_en "Add Paragraph Style", native_de "Absatzformat hinzufügen", reuse_en "Add Paragraph Style", reuse_de "Absatzformat hinzufügen";
        delete_paragraph_style: native_en "Delete Paragraph Style", native_de "Absatzformat löschen", reuse_en "Delete Paragraph Style", reuse_de "Absatzformat löschen";
        add_parent_page: native_en "Add Parent Page", native_de "Musterseite hinzufügen", reuse_en "Add Parent Page", reuse_de "Musterseite hinzufügen";
        delete_parent_page: native_en "Delete Parent Page", native_de "Musterseite löschen", reuse_en "Delete Parent Page", reuse_de "Musterseite löschen";
        add_spread: native_en "Add Spread", native_de "Doppelseite hinzufügen", reuse_en "Add Spread", reuse_de "Doppelseite hinzufügen";
        delete_spread: native_en "Delete Spread", native_de "Doppelseite löschen", reuse_en "Delete Spread", reuse_de "Doppelseite löschen";
        delete_layer: native_en "Delete Empty Layer", native_de "Leere Ebene löschen", reuse_en "Delete Empty Layer", reuse_de "Leere Ebene löschen";
        capture_parent: native_en "Use Active Page Content", native_de "Inhalt der aktiven Seite verwenden", reuse_en "Use Active Page Content", reuse_de "Inhalt der aktiven Seite verwenden";
        data_key: native_en "Field Name", native_de "Feldname", reuse_en "Field Name", reuse_de "Feldname";
        data_value: native_en "Value", native_de "Wert", reuse_en "Value", reuse_de "Wert";
        data_text: native_en "Text", native_de "Text", reuse_en "Text", reuse_de "Text";
        data_number: native_en "Number", native_de "Zahl", reuse_en "Number", reuse_de "Zahl";
        data_boolean: native_en "Boolean", native_de "Wahrheitswert", reuse_en "Boolean", reuse_de "Wahrheitswert";
        data_null: native_en "Empty Value", native_de "Leerer Wert", reuse_en "Empty Value", reuse_de "Leerer Wert";
        data_list: native_en "List", native_de "Liste", reuse_en "List", reuse_de "Liste";
        data_object: native_en "Object", native_de "Objekt", reuse_en "Object", reuse_de "Objekt";
        data_bytes: native_en "Bytes (Hex)", native_de "Bytes (Hex)", reuse_en "Bytes (Hex)", reuse_de "Bytes (Hex)";
        add_data_member: native_en "Add Field", native_de "Feld hinzufügen", reuse_en "Add Field", reuse_de "Feld hinzufügen";
        delete_data_member: native_en "Delete Field", native_de "Feld löschen", reuse_en "Delete Field", reuse_de "Feld löschen";
        clear_data_fields: native_en "Clear Data Fields", native_de "Datenfelder entfernen", reuse_en "Clear Data Fields", reuse_de "Datenfelder entfernen";
        clear_style_runs: native_en "Clear Style Runs", native_de "Formatbereiche entfernen", reuse_en "Clear Style Runs", reuse_de "Formatbereiche entfernen";
        add_story: native_en "Add Story", native_de "Textfluss hinzufügen", reuse_en "Add Story", reuse_de "Textfluss hinzufügen";
        delete_story: native_en "Delete Unused Story", native_de "Unbenutzten Textfluss löschen", reuse_en "Delete Unused Story", reuse_de "Unbenutzten Textfluss löschen";
        shared_parent_frame: native_en "Edit Shared Parent Frame", native_de "Rahmen der Musterseite bearbeiten", reuse_en "Edit Shared Parent Frame", reuse_de "Rahmen der Musterseite bearbeiten";
        parent_frame_scope: native_en "Position and flags override this page. Parent-frame properties and story/link edits are shared.", native_de "Position und Status gelten für diese Seite. Eigenschaften der Musterseite und Text-/Verknüpfungsänderungen sind gemeinsam.", reuse_en "Position and flags override this page. Parent-frame properties and story/link edits are shared.", reuse_de "Position und Status gelten für diese Seite. Eigenschaften der Musterseite und Text-/Verknüpfungsänderungen sind gemeinsam.";
        guide: native_en "Guide", native_de "Hilfslinie", reuse_en "Guide", reuse_de "Hilfslinie";
        add_guide: native_en "Add Guide", native_de "Hilfslinie hinzufügen", reuse_en "Add Guide", reuse_de "Hilfslinie hinzufügen";
        delete_unused_links: native_en "Delete Unused Links", native_de "Unbenutzte Verknüpfungen löschen", reuse_en "Delete Unused Links", reuse_de "Unbenutzte Verknüpfungen löschen";
        delete_unused_link: native_en "Delete Unused Link", native_de "Unbenutzte Verknüpfung löschen", reuse_en "Delete Unused Link", reuse_de "Unbenutzte Verknüpfung löschen";
        delete_guide: native_en "Delete Guide", native_de "Hilfslinie löschen", reuse_en "Delete Guide", reuse_de "Hilfslinie löschen";
    }
}
//#endregion 🔖️Labels

//#region 🔖️Resolvers
/// 🗣️ Resolves the active label set from the shared OS-owned view context.
pub fn layout_labels(view_state: &semio_plugin::ViewModel) -> &'static LayoutLabels {
    semio_plugin::resolve_labels::<LayoutLabels>(view_state)
}

/// 🗣️ The word of a built-in frame kind; any other kind reads as a card.
pub fn frame_word(kind: &str, labels: &LayoutLabels) -> &'static str {
    match kind {
        "rect" => labels.kind_rect,
        "text" => labels.kind_text,
        "image" => labels.kind_image,
        _ => labels.kind_card,
    }
    .as_str()
}

/// 🗣️ A card descriptor's label in the language of `labels`.
pub fn card_text(label: CardLabel, labels: &LayoutLabels) -> &'static str {
    if labels.language.as_str() == "de" { label.de } else { label.en }
}

/// 🗣️ A card kind's name, or its raw id when no row offers it.
pub fn card_name(card_kind: &str, labels: &LayoutLabels) -> String {
    cards::entry(card_kind).map_or_else(|| card_kind.to_string(), |card| card_text(card.descriptor.label, labels).to_string())
}

/// 🗣️ Fills a localized preflight message template's positional `{}` placeholders, in order, with the given values.
pub fn preflight_msg(template: LabelText, args: &[&str]) -> String {
    let mut result = template.as_str().to_string();
    for arg in args {
        result = result.replacen("{}", arg, 1);
    }
    result
}
//#endregion 🔖️Resolvers

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
