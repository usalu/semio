//! 🗣️ GIS 2D play app — the single `app_labels!` block plus the locale resolvers every taxonomy node
//! reaches for.

//#region 🔖️Labels
semio_ui_locale::app_labels! {
    /// 🗣️ Complete UI label set for the GIS 2D app; one field per label makes every locale combination compile-checked.
    pub struct Gis2dPlayLabels {
        window_map: native_en "Map", native_de "Karte", reuse_en "Map", reuse_de "Karte";
        mode_edit: native_en "Edit", native_de "Bearbeiten", reuse_en "Edit", reuse_de "Bearbeiten";
        layer_raster: native_en "Raster", native_de "Raster", reuse_en "Raster", reuse_de "Raster";
        layer_water: native_en "Water", native_de "Wasser", reuse_en "Water", reuse_de "Wasser";
        layer_land: native_en "Land", native_de "Land", reuse_en "Land", reuse_de "Land";
        layer_roads: native_en "Roads", native_de "Straßen", reuse_en "Roads", reuse_de "Straßen";
        layer_buildings: native_en "Buildings", native_de "Gebäude", reuse_en "Buildings", reuse_de "Gebäude";
        layer_borders: native_en "Borders", native_de "Grenzen", reuse_en "Borders", reuse_de "Grenzen";
        layer_map_labels: native_en "Labels", native_de "Beschriftungen", reuse_en "Labels", reuse_de "Beschriftungen";
        layer_positions: native_en "Positions", native_de "Positionen", reuse_en "Positions", reuse_de "Positionen";
        layer_position_labels: native_en "Position Labels", native_de "Positionsbeschriftungen", reuse_en "Position Labels", reuse_de "Positionsbeschriftungen";
        layer_routes: native_en "Routes", native_de "Routen", reuse_en "Routes", reuse_de "Routen";
        layer_regions: native_en "Regions", native_de "Regionen", reuse_en "Regions", reuse_de "Regionen";
        show: native_en "Show", native_de "Anzeigen", reuse_en "Show", reuse_de "Anzeigen";
        hide: native_en "Hide", native_de "Ausblenden", reuse_en "Hide", reuse_de "Ausblenden";
        layers: native_en "Layers", native_de "Ebenen", reuse_en "Layers", reuse_de "Ebenen";
        map_view: native_en "Map View", native_de "Kartenansicht", reuse_en "Map View", reuse_de "Kartenansicht";
        render_mode: native_en "Render Mode", native_de "Darstellungsmodus", reuse_en "Render Mode", reuse_de "Darstellungsmodus";
        render_mode_image: native_en "Image", native_de "Bild", reuse_en "Image", reuse_de "Bild";
        render_mode_vector: native_en "Vector", native_de "Vektor", reuse_en "Vector", reuse_de "Vektor";
        render_mode_combined: native_en "Combined", native_de "Kombiniert", reuse_en "Combined", reuse_de "Kombiniert";
        vector_style: native_en "Vector Style", native_de "Vektorstil", reuse_en "Vector Style", reuse_de "Vektorstil";
        vector_style_colored: native_en "Colored", native_de "Farbig", reuse_en "Colored", reuse_de "Farbig";
        vector_style_figure_ground: native_en "Figure Ground", native_de "Figur-Grund", reuse_en "Figure Ground", reuse_de "Figur-Grund";
        vector_style_inverted_figure: native_en "Inverted Figure", native_de "Invertierte Figur", reuse_en "Inverted Figure", reuse_de "Invertierte Figur";
        lod_mode: native_en "LOD Mode", native_de "LOD-Modus", reuse_en "LOD Mode", reuse_de "LOD-Modus";
        lod_automatic: native_en "Automatic", native_de "Automatisch", reuse_en "Automatic", reuse_de "Automatisch";
        layers_group: native_en "Layers", native_de "Ebenen", reuse_en "Layers", reuse_de "Ebenen";
        layer_weights_group: native_en "Layer Weights", native_de "Ebenengewichte", reuse_en "Layer Weights", reuse_de "Ebenengewichte";
        weight_suffix: native_en "weight", native_de "Gewicht", reuse_en "weight", reuse_de "Gewicht";
        map_layer: native_en "Map Layer", native_de "Kartenebene", reuse_en "Map Layer", reuse_de "Kartenebene";
        schema: native_en "Schema", native_de "Schema", reuse_en "Schema", reuse_de "Schema";
        layers_visible: native_en "Layers visible", native_de "Sichtbare Ebenen", reuse_en "Layers visible", reuse_de "Sichtbare Ebenen";
        selected: native_en "Selected", native_de "Ausgewählt", reuse_en "Selected", reuse_de "Ausgewählt";
        visible: native_en "Visible", native_de "Sichtbar", reuse_en "Visible", reuse_de "Sichtbar";
        feature: native_en "Feature", native_de "Objekt", reuse_en "Feature", reuse_de "Objekt";
        feature_kind: native_en "Kind", native_de "Art", reuse_en "Kind", reuse_de "Art";
        feature_label: native_en "Label", native_de "Beschriftung", reuse_en "Label", reuse_de "Beschriftung";
        feature_longitude: native_en "Longitude", native_de "Längengrad", reuse_en "Longitude", reuse_de "Längengrad";
        feature_latitude: native_en "Latitude", native_de "Breitengrad", reuse_en "Latitude", reuse_de "Breitengrad";
        yes: native_en "Yes", native_de "Ja", reuse_en "Yes", reuse_de "Ja";
        no: native_en "No", native_de "Nein", reuse_en "No", reuse_de "Nein";
        total_length: native_en "Total length", native_de "Gesamtlänge", reuse_en "Total length", reuse_de "Gesamtlänge";
        total_area: native_en "Total area", native_de "Gesamtfläche", reuse_en "Total area", reuse_de "Gesamtfläche";
        bounds_longitude: native_en "Longitude range", native_de "Längengradbereich", reuse_en "Longitude range", reuse_de "Längengradbereich";
        bounds_latitude: native_en "Latitude range", native_de "Breitengradbereich", reuse_en "Latitude range", reuse_de "Breitengradbereich";
        vertices: native_en "Vertices", native_de "Stützpunkte", reuse_en "Vertices", reuse_de "Stützpunkte";
        length: native_en "Length", native_de "Länge", reuse_en "Length", reuse_de "Länge";
        area: native_en "Area", native_de "Fläche", reuse_en "Area", reuse_de "Fläche";
        collection: native_en "Collection", native_de "Sammlung", reuse_en "Collection", reuse_de "Sammlung";
        identifier: native_en "Identifier", native_de "Kennung", reuse_en "Identifier", reuse_de "Kennung";
        kind_position: native_en "Position", native_de "Position", reuse_en "Position", reuse_de "Position";
        kind_route: native_en "Route", native_de "Route", reuse_en "Route", reuse_de "Route";
        kind_region: native_en "Region", native_de "Region", reuse_en "Region", reuse_de "Region";
        kind_unknown: native_en "Unknown", native_de "Unbekannt", reuse_en "Unknown", reuse_de "Unbekannt";
        selection: native_en "Selection", native_de "Auswahl", reuse_en "Selection", reuse_de "Auswahl";
        delete_feature: native_en "Delete Feature", native_de "Objekt löschen", reuse_en "Delete Feature", reuse_de "Objekt löschen";
        delete_selection: native_en "Delete Selection", native_de "Auswahl löschen", reuse_en "Delete Selection", reuse_de "Auswahl löschen";
        properties: native_en "Properties", native_de "Eigenschaften", reuse_en "Properties", reuse_de "Eigenschaften";
        new_attribute: native_en "New attribute (name = value)", native_de "Neues Attribut (Name = Wert)", reuse_en "New attribute (name = value)", reuse_de "Neues Attribut (Name = Wert)";
        remove_attribute: native_en "Remove attribute", native_de "Attribut entfernen", reuse_en "Remove attribute", reuse_de "Attribut entfernen";
        snapping: native_en "Snapping", native_de "Einrasten", reuse_en "Snapping", reuse_de "Einrasten";
        imported_renamed: native_en "Imported features renamed because their id was already in use: {count}", native_de "Importierte Objekte, die umbenannt wurden, weil ihre Id schon vergeben war: {count}", reuse_en "Imported features renamed because their id was already in use: {count}", reuse_de "Importierte Objekte, die umbenannt wurden, weil ihre Id schon vergeben war: {count}";
        imported_without_geometry: native_en "Features without a geometry that were not imported: {count}", native_de "Objekte ohne Geometrie, die nicht importiert wurden: {count}", reuse_en "Features without a geometry that were not imported: {count}", reuse_de "Objekte ohne Geometrie, die nicht importiert wurden: {count}";
        style_color: native_en "Colour", native_de "Farbe", reuse_en "Colour", reuse_de "Farbe";
        style_width: native_en "Width", native_de "Breite", reuse_en "Width", reuse_de "Breite";
        style_opacity: native_en "Opacity", native_de "Deckkraft", reuse_en "Opacity", reuse_de "Deckkraft";
        table: native_en "Feature Table", native_de "Objekttabelle", reuse_en "Feature Table", reuse_de "Objekttabelle";
        table_geometry: native_en "Geometry", native_de "Geometrie", reuse_en "Geometry", reuse_de "Geometrie";
        table_name: native_en "Name", native_de "Name", reuse_en "Name", reuse_de "Name";
        table_filter: native_en "Filter rows", native_de "Zeilen filtern", reuse_en "Filter rows", reuse_de "Zeilen filtern";
        table_sort: native_en "Sort by", native_de "Sortieren nach", reuse_en "Sort by", reuse_de "Sortieren nach";
        table_ascending: native_en "Ascending", native_de "Aufsteigend", reuse_en "Ascending", reuse_de "Aufsteigend";
        table_descending: native_en "Descending", native_de "Absteigend", reuse_en "Descending", reuse_de "Absteigend";
        table_previous: native_en "Previous page", native_de "Vorherige Seite", reuse_en "Previous page", reuse_de "Vorherige Seite";
        table_next: native_en "Next page", native_de "Nächste Seite", reuse_en "Next page", reuse_de "Nächste Seite";
        table_focus: native_en "Focus", native_de "Fokussieren", reuse_en "Focus", reuse_de "Fokussieren";
        layer_default: native_en "Layer default", native_de "Ebenenstandard", reuse_en "Layer default", reuse_de "Ebenenstandard";
        use_layer_default: native_en "Use layer default", native_de "Ebenenstandard verwenden", reuse_en "Use layer default", reuse_de "Ebenenstandard verwenden";
        style_color_value: native_en "Colour as #rrggbb", native_de "Farbe als #rrggbb", reuse_en "Colour as #rrggbb", reuse_de "Farbe als #rrggbb";
        features_selected: native_en "Features selected: {count}", native_de "Ausgewählte Objekte: {count}", reuse_en "Features selected: {count}", reuse_de "Ausgewählte Objekte: {count}";
        decimal_separator: native_en ".", native_de ",", reuse_en ".", reuse_de ",";
    }
}

/// 🗣️ Resolves the active label set from the canonical shared view state.
pub fn gis2d_labels(view_state: &semio_plugin::ViewModel) -> &'static Gis2dPlayLabels {
    semio_plugin::resolve_labels::<Gis2dPlayLabels>(view_state)
}

/// 🗣️ Resolves a standard map layer's display label from its stable id; an unknown id stays visible as itself.
pub fn gis2d_layer_label<'a>(layer_id: &'a str, labels: &Gis2dPlayLabels) -> &'a str {
    match layer_id {
        "raster" => labels.layer_raster.as_str(),
        "water" => labels.layer_water.as_str(),
        "land" => labels.layer_land.as_str(),
        "roads" => labels.layer_roads.as_str(),
        "buildings" => labels.layer_buildings.as_str(),
        "borders" => labels.layer_borders.as_str(),
        "labels" => labels.layer_map_labels.as_str(),
        "positions" => labels.layer_positions.as_str(),
        "positionLabels" => labels.layer_position_labels.as_str(),
        "routes" => labels.layer_routes.as_str(),
        "regions" => labels.layer_regions.as_str(),
        _ => layer_id,
    }
}
//#endregion 🔖️Labels

//#region 🧪️Tests

//#endregion 🧪️Tests

//#region 🧩️ArtifactItems2
pub mod artifact_items_2 {
/// ♻️ This synchronous executable retains no callback child between invocations.
pub fn gis_map_inference_demands(_request:&semio_plugin::ArtifactInferenceExecutionRequest<'_>,_copy:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(semio_framework_value::RetirementDemand::default())}
}
//#endregion 🧩️ArtifactItems2
