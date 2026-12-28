//! 🗣️ CAD app — the single `app_labels!` block for the whole app plus the resolvers that pick a cell
//! from the shared OS-owned view context. Every taxonomy node that renders text reads its
//! strings from here; there is deliberately no second label set anywhere in the plugin.

use semio_s_artifact_cad_cad_typology::load_typology;
use semio_ui_locale::{AppLabels, Locale, Terminology};
use semio_plugin::ViewModel;
use semio_s_artifact_cad_cad_model::geometry::{CadObject, CadObjectName};
use semio_s_artifact_cad_cad_model::snapshot::{CadLayer, CadMaterial, CadNode};

//#region 🔖️Terminology
semio_ui_locale::app_labels! {
    /// 🗣️ Complete UI label set for the CAD app; one field per label makes every terminology×locale combination compile-checked.
    pub struct CadLabels {
        object: native_en "Object", native_de "Objekt", reuse_en "Building component", reuse_de "Baukomponente";
        objects: native_en "Objects", native_de "Objekte", reuse_en "Building components", reuse_de "Baukomponenten";
        primitive: native_en "Primitive", native_de "Grundkörper", reuse_en "Component part", reuse_de "Bauteil";
        solids: native_en "Solids", native_de "Volumenkörper", reuse_en "Solids", reuse_de "Volumenkörper";
        pane_shape: native_en "Shape", native_de "Form", reuse_en "Shape", reuse_de "Form";
        pane_building: native_en "Building", native_de "Gebäude", reuse_en "Building", reuse_de "Gebäude";
        pane_energy: native_en "Energy", native_de "Energie", reuse_en "Energy", reuse_de "Energie";
        pane_structure_classic: native_en "Structure Classic", native_de "Tragwerk Klassisch", reuse_en "Structure Classic", reuse_de "Tragwerk Klassisch";
        references: native_en "References", native_de "Referenzen", reuse_en "References", reuse_de "Referenzen";
        nodes: native_en "Nodes", native_de "Knoten", reuse_en "Nodes", reuse_de "Knoten";
        typologies: native_en "Typologies", native_de "Typologien", reuse_en "Typologies", reuse_de "Typologien";
        reference: native_en "Reference", native_de "Referenz", reuse_en "Reference", reuse_de "Referenz";
        node: native_en "Node", native_de "Knoten", reuse_en "Node", reuse_de "Knoten";
        hide: native_en "Hide", native_de "Ausblenden", reuse_en "Hide", reuse_de "Ausblenden";
        show: native_en "Show", native_de "Anzeigen", reuse_en "Show", reuse_de "Anzeigen";
        lock: native_en "Lock", native_de "Sperren", reuse_en "Lock", reuse_de "Sperren";
        unlock: native_en "Unlock", native_de "Entsperren", reuse_en "Unlock", reuse_de "Entsperren";
        duplicate: native_en "Duplicate", native_de "Duplizieren", reuse_en "Duplicate", reuse_de "Duplizieren";
        delete: native_en "Delete", native_de "Löschen", reuse_en "Delete", reuse_de "Löschen";
        label: native_en "Label", native_de "Bezeichnung", reuse_en "Label", reuse_de "Bezeichnung";
        typology: native_en "Typology", native_de "Typologie", reuse_en "Typology", reuse_de "Typologie";
        hidden: native_en "Hidden", native_de "Ausgeblendet", reuse_en "Hidden", reuse_de "Ausgeblendet";
        locked: native_en "Locked", native_de "Gesperrt", reuse_en "Locked", reuse_de "Gesperrt";
        position: native_en "Position", native_de "Position", reuse_en "Position", reuse_de "Position";
        scale: native_en "Scale", native_de "Skalierung", reuse_en "Scale", reuse_de "Skalierung";
        rotation: native_en "Rotation", native_de "Drehung", reuse_en "Rotation", reuse_de "Drehung";
        slot: native_en "Slot", native_de "Platz", reuse_en "Slot", reuse_de "Platz";
        kind: native_en "Kind", native_de "Art", reuse_en "Kind", reuse_de "Art";
        id: native_en "Id", native_de "Id", reuse_en "Id", reuse_de "Id";
        source: native_en "Source", native_de "Quelle", reuse_en "Source", reuse_de "Quelle";
        width_world: native_en "Width (world)", native_de "Breite (Weltkoordinaten)", reuse_en "Width (world)", reuse_de "Breite (Weltkoordinaten)";
        none_placeholder: native_en "(none)", native_de "(keine)", reuse_en "(none)", reuse_de "(keine)";
        schema: native_en "Schema", native_de "Schema", reuse_en "Schema", reuse_de "Schema";
        utility: native_en "Utility", native_de "Werkzeug", reuse_en "Utility", reuse_de "Werkzeug";
        action_placeholder: native_en "Key, value or command (f, 3, dist 3)", native_de "Taste, Wert oder Befehl (f, 3, dist 3)", reuse_en "Key, value or command (f, 3, dist 3)", reuse_de "Taste, Wert oder Befehl (f, 3, dist 3)";
        selected: native_en "selected", native_de "ausgewählt", reuse_en "selected", reuse_de "ausgewählt";
        step: native_en "Step", native_de "Schritt", reuse_en "Step", reuse_de "Schritt";
        step_idle: native_en "Ready", native_de "Bereit", reuse_en "Ready", reuse_de "Bereit";
        step_moved: native_en "Moved", native_de "Verschoben", reuse_en "Moved", reuse_de "Verschoben";
        step_copied: native_en "Copied", native_de "Kopiert", reuse_en "Copied", reuse_de "Kopiert";
        step_rotated: native_en "Rotated", native_de "Gedreht", reuse_en "Rotated", reuse_de "Gedreht";
        step_scaled: native_en "Scaled", native_de "Skaliert", reuse_en "Scaled", reuse_de "Skaliert";
        step_nothing: native_en "Nothing to commit", native_de "Nichts zu übernehmen", reuse_en "Nothing to commit", reuse_de "Nichts zu übernehmen";
        step_committed: native_en "objects added", native_de "Objekte übernommen", reuse_en "building components added", reuse_de "Baukomponenten übernommen";
        step_committed_one: native_en "object added", native_de "Objekt übernommen", reuse_en "building component added", reuse_de "Baukomponente übernommen";
        step_ambiguous: native_en "Ambiguous", native_de "Mehrdeutig", reuse_en "Ambiguous", reuse_de "Mehrdeutig";
        step_not_yet: native_en "Nothing to confirm yet", native_de "Noch nichts zu bestätigen", reuse_en "Nothing to confirm yet", reuse_de "Noch nichts zu bestätigen";
        step_no_tool: native_en "No tool is running: choose one first", native_de "Kein Werkzeug aktiv: zuerst eines wählen", reuse_en "No tool is running: choose one first", reuse_de "Kein Werkzeug aktiv: zuerst eines wählen";
        this_object: native_en "the selected object", native_de "das ausgewählte Objekt", reuse_en "the selected building component", reuse_de "die ausgewählte Baukomponente";
        picked: native_en "Picked", native_de "Gewählt", reuse_en "Picked", reuse_de "Gewählt";
        tool_other_window: native_en "belongs to another view: click into that view first", native_de "gehört zu einer anderen Ansicht: zuerst in diese Ansicht klicken", reuse_en "belongs to another view: click into that view first", reuse_de "gehört zu einer anderen Ansicht: zuerst in diese Ansicht klicken";
        select_to_edit: native_en "Select an object to edit its properties", native_de "Ein Objekt auswählen, um seine Eigenschaften zu bearbeiten", reuse_en "Select a building component to edit its properties", reuse_de "Eine Baukomponente auswählen, um ihre Eigenschaften zu bearbeiten";
        step_done: native_en "Committed", native_de "Übernommen", reuse_en "Committed", reuse_de "Übernommen";
        step_rejected: native_en "Rejected", native_de "Abgelehnt", reuse_en "Rejected", reuse_de "Abgelehnt";
        step_distance: native_en "Distance", native_de "Abstand", reuse_en "Distance", reuse_de "Abstand";
        step_area: native_en "Area", native_de "Fläche", reuse_en "Area", reuse_de "Fläche";
        step_volume: native_en "Volume", native_de "Volumen", reuse_en "Volume", reuse_de "Volumen";
        step_unknown: native_en "Unknown", native_de "Unbekannt", reuse_en "Unknown", reuse_de "Unbekannt";
        layer: native_en "Layer", native_de "Ebene", reuse_en "Layer", reuse_de "Ebene";
        layers: native_en "Layers", native_de "Ebenen", reuse_en "Layers", reuse_de "Ebenen";
        add_layer: native_en "Add layer", native_de "Ebene hinzufügen", reuse_en "Add layer", reuse_de "Ebene hinzufügen";
        name: native_en "Name", native_de "Name", reuse_en "Name", reuse_de "Name";
        color: native_en "Colour", native_de "Farbe", reuse_en "Colour", reuse_de "Farbe";
        material: native_en "Material", native_de "Material", reuse_en "Material", reuse_de "Material";
        inherit_color: native_en "Use inherited colour", native_de "Geerbte Farbe verwenden", reuse_en "Use inherited colour", reuse_de "Geerbte Farbe verwenden";
        unassigned: native_en "(none)", native_de "(keine)", reuse_en "(none)", reuse_de "(keine)";
        move_up: native_en "Move up", native_de "Nach oben", reuse_en "Move up", reuse_de "Nach oben";
        move_down: native_en "Move down", native_de "Nach unten", reuse_en "Move down", reuse_de "Nach unten";
        assign_selection: native_en "Move selection here", native_de "Auswahl hierher verschieben", reuse_en "Move selection here", reuse_de "Auswahl hierher verschieben";
        members: native_en "Members", native_de "Mitglieder", reuse_en "Members", reuse_de "Mitglieder";
        step_angle: native_en "Angle", native_de "Winkel", reuse_en "Angle", reuse_de "Winkel";
        step_annotated: native_en "Annotation added", native_de "Beschriftung hinzugefügt", reuse_en "Annotation added", reuse_de "Beschriftung hinzugefügt";
        step_plane_set: native_en "Construction plane set", native_de "Konstruktionsebene gesetzt", reuse_en "Construction plane set", reuse_de "Konstruktionsebene gesetzt";
        annotations: native_en "Annotations", native_de "Beschriftungen", reuse_en "Annotations", reuse_de "Beschriftungen";
        construction_planes: native_en "Construction planes", native_de "Konstruktionsebenen", reuse_en "Construction planes", reuse_de "Konstruktionsebenen";
        plane_world_xy: native_en "Ground plane (XY)", native_de "Grundebene (XY)", reuse_en "Ground plane (XY)", reuse_de "Grundebene (XY)";
        plane_world_xz: native_en "Front plane (XZ)", native_de "Frontebene (XZ)", reuse_en "Front plane (XZ)", reuse_de "Frontebene (XZ)";
        plane_world_yz: native_en "Side plane (YZ)", native_de "Seitenebene (YZ)", reuse_en "Side plane (YZ)", reuse_de "Seitenebene (YZ)";
        construction_plane: native_en "Construction plane", native_de "Konstruktionsebene", reuse_en "Construction plane", reuse_de "Konstruktionsebene";
        plane_activate: native_en "Draw on this plane", native_de "Auf dieser Ebene zeichnen", reuse_en "Draw on this plane", reuse_de "Auf dieser Ebene zeichnen";
        plane_active: native_en "Active", native_de "Aktiv", reuse_en "Active", reuse_de "Aktiv";
        remove_entry: native_en "Delete", native_de "Löschen", reuse_en "Delete", reuse_de "Löschen";
        annotation_linear: native_en "Linear dimension", native_de "Lineare Bemaßung", reuse_en "Linear dimension", reuse_de "Lineare Bemaßung";
        annotation_aligned: native_en "Aligned dimension", native_de "Ausgerichtete Bemaßung", reuse_en "Aligned dimension", reuse_de "Ausgerichtete Bemaßung";
        annotation_angular: native_en "Angle dimension", native_de "Winkelbemaßung", reuse_en "Angle dimension", reuse_de "Winkelbemaßung";
        annotation_radial: native_en "Radius dimension", native_de "Radiusbemaßung", reuse_en "Radius dimension", reuse_de "Radiusbemaßung";
        annotation_note: native_en "Note", native_de "Notiz", reuse_en "Note", reuse_de "Notiz";
        annotation_text: native_en "Text", native_de "Text", reuse_en "Text", reuse_de "Text";
        annotation_offset_x: native_en "Offset X", native_de "Versatz X", reuse_en "Offset X", reuse_de "Versatz X";
        annotation_offset_y: native_en "Offset Y", native_de "Versatz Y", reuse_en "Offset Y", reuse_de "Versatz Y";
        annotation_offset_z: native_en "Offset Z", native_de "Versatz Z", reuse_en "Offset Z", reuse_de "Versatz Z";
        annotation_measured: native_en "Measured value", native_de "Messwert", reuse_en "Measured value", reuse_de "Messwert";
        plane_label: native_en "Name", native_de "Name", reuse_en "Name", reuse_de "Name";
        mixed: native_en "Mixed", native_de "Verschieden", reuse_en "Mixed", reuse_de "Verschieden";
        details: native_en "Details", native_de "Details", reuse_en "Details", reuse_de "Details";
        state: native_en "State", native_de "Zustand", reuse_en "State", reuse_de "Zustand";
        placement: native_en "Placement", native_de "Lage", reuse_en "Placement", reuse_de "Lage";
        measured: native_en "Measured", native_de "Gemessen", reuse_en "Measured", reuse_de "Gemessen";
        surface_area: native_en "Surface area", native_de "Oberfläche", reuse_en "Surface area", reuse_de "Oberfläche";
        curve_length: native_en "Length", native_de "Länge", reuse_en "Length", reuse_de "Länge";
        component_face: native_en "Face", native_de "Fläche", reuse_en "Face", reuse_de "Fläche";
        component_edge: native_en "Edge", native_de "Kante", reuse_en "Edge", reuse_de "Kante";
        component_vertex: native_en "Vertex", native_de "Eckpunkt", reuse_en "Vertex", reuse_de "Eckpunkt";
        component_radius: native_en "Radius", native_de "Radius", reuse_en "Radius", reuse_de "Radius";
        bounds: native_en "Bounds", native_de "Ausdehnung", reuse_en "Bounds", reuse_de "Ausdehnung";
        plane_origin: native_en "Origin", native_de "Ursprung", reuse_en "Origin", reuse_de "Ursprung";
    }
}

/// 🗣️ Reports whether the OS-owned view context requests German labels.
pub fn cad_is_de_locale(view_state: &ViewModel) -> bool {
    view_state.locale == Locale::De
}

/// 🗣️ Resolves the active CAD label set from the OS-owned view context.
pub fn cad_labels(view_state: &ViewModel) -> &'static CadLabels {
    semio_plugin::resolve_labels::<CadLabels>(view_state)
}

/// 🗣️ A typology's display label in the viewer's language, read from its `spatial.typology` asset; an unknown id reads as the raw id.
pub fn typology_label<'a>(typology: &'a str, labels: &CadLabels) -> &'a str {
    load_typology(typology).map_or(typology, |spec| spec.label.resolve(Terminology::Native, labels.locale()))
}

/// 🏷️ A cad object's name as the viewer reads it: typed text as is, a generated name resolved from its stable key with the viewer's `axes`. Without a view context (`None`) a generated name reads as its language-neutral key, never as text of any language.
pub fn object_name(object: &CadObject, axes: Option<(Terminology, Locale)>) -> String {
    let numbered = |stem: String, ordinal: Option<u32>, part: Option<u32>| match (ordinal, part) {
        (Some(ordinal), Some(part)) => format!("{stem} {ordinal}.{part}"),
        (Some(ordinal), None) => format!("{stem} {ordinal}"),
        (None, _) => stem,
    };
    match &object.label {
        CadObjectName::Literal { text } => text.clone(),
        CadObjectName::Interaction { interaction_id, ordinal, part } => {
            let stem = axes.and_then(|(terminology, locale)| semio_s_artifact_cad_cad_interaction::interaction_by_id(interaction_id).map(|entry| entry.label.resolve(terminology, locale).to_string())).unwrap_or_else(|| interaction_id.clone());
            numbered(stem, Some(*ordinal), *part)
        }
        CadObjectName::Typology { ordinal } => {
            let stem = axes.map_or_else(|| object.typology.clone(), |(terminology, locale)| typology_label(&object.typology, CadLabels::labels(locale, terminology)).to_string());
            numbered(stem, *ordinal, None)
        }
    }
}

/// 🕸️ A scene node's name as the viewer reads it: typed text as is, an unnamed node as the viewer's word for a node followed by the ordinal of its id (`Node 3`, `Knoten 3`), so no language is stored in the document.
pub fn node_name(node: &CadNode, labels: &CadLabels) -> String {
    if !node.label.is_empty() {
        return node.label.clone();
    }
    let ordinal = node.id.rsplit_once('-').map_or(node.id.as_str(), |(_, ordinal)| ordinal);
    format!("{} {ordinal}", labels.node.as_str())
}

/// 🗂️ A layer's name as the viewer reads it: typed text as is, an unnamed layer as the viewer's word for a layer followed by the ordinal of its id.
pub fn layer_name(layer: &CadLayer, labels: &CadLabels) -> String {
    if !layer.name.is_empty() {
        return layer.name.clone();
    }
    let ordinal = layer.id.rsplit_once('-').map_or(layer.id.as_str(), |(_, ordinal)| ordinal);
    format!("{} {ordinal}", labels.layer.as_str())
}

/// 🧱️ A catalogue material's name in the viewer's language.
pub fn material_name(material: &CadMaterial, labels: &CadLabels) -> &'static str {
    if labels.locale() == Locale::De { material.label_de } else { material.label_en }
}
//#endregion 🔖️Terminology
