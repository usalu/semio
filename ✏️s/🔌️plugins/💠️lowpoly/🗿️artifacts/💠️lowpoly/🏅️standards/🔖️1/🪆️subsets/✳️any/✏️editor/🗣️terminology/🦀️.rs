//! 🗣️ Lowpoly play app — the single `app_labels!` label set. Never split across taxonomy nodes: every
//! window/panel/option component imports `LowpolyLabels` from here.

//#region 🔖️Labels
semio_ui_locale::app_labels! {
    /// 🗣️ Complete UI label set for the lowpoly mesh editor; one field per label makes every locale combination compile-checked.
    pub struct LowpolyLabels {
        loss_picture: native_en "the model (only a picture)", native_de "das Modell (nur ein Bild)", reuse_en "the model (only a picture)", reuse_de "das Modell (nur ein Bild)";
        loss_ngons: native_en "n-gons (split into triangles)", native_de "N-Ecke (in Dreiecke geteilt)", reuse_en "n-gons (split into triangles)", reuse_de "N-Ecke (in Dreiecke geteilt)";
        loss_names: native_en "object names", native_de "Objektnamen", reuse_en "object names", reuse_de "Objektnamen";
        loss_transforms: native_en "separate transforms (baked into the points)", native_de "eigene Transformationen (in die Punkte eingerechnet)", reuse_en "separate transforms (baked into the points)", reuse_de "eigene Transformationen (in die Punkte eingerechnet)";
        loss_uvs: native_en "UV coordinates", native_de "UV-Koordinaten", reuse_en "UV coordinates", reuse_de "UV-Koordinaten";
        loss_colors: native_en "vertex colours", native_de "Eckpunktfarben", reuse_en "vertex colours", reuse_de "Eckpunktfarben";
        loss_paint: native_en "paint", native_de "Bemalung", reuse_en "paint", reuse_de "Bemalung";
        loss_textures: native_en "separate textures", native_de "getrennte Texturen", reuse_en "separate textures", reuse_de "getrennte Texturen";
        loss_smoothing: native_en "smooth shading", native_de "weiche Schattierung", reuse_en "smooth shading", reuse_de "weiche Schattierung";
        loss_options: native_en "the up axis and triangulation options", native_de "die Optionen Hochachse und Triangulieren", reuse_en "the up axis and triangulation options", reuse_de "die Optionen Hochachse und Triangulieren";
        export_losses: native_en "{name} does not keep: {losses}.", native_de "{name} enthält nicht: {losses}.", reuse_en "{name} does not keep: {losses}.", reuse_de "{name} enthält nicht: {losses}.";
        import_skipped: native_en "{count} elements without a surface were skipped ({kinds}).", native_de "{count} Elemente ohne Fläche wurden übersprungen ({kinds}).", reuse_en "{count} elements without a surface were skipped ({kinds}).", reuse_de "{count} Elemente ohne Fläche wurden übersprungen ({kinds}).";
        import_dropped_faces: native_en "{count} unusable faces were left out.", native_de "{count} unbrauchbare Flächen wurden weggelassen.", reuse_en "{count} unusable faces were left out.", reuse_de "{count} unbrauchbare Flächen wurden weggelassen.";
        import_merged_parts: native_en "{count} parts were merged into one object.", native_de "{count} Teile wurden zu einem Objekt zusammengefasst.", reuse_en "{count} parts were merged into one object.", reuse_de "{count} Teile wurden zu einem Objekt zusammengefasst.";
        failed_model: native_en "Failed to load lowpoly document", native_de "Lowpoly-Dokument konnte nicht geladen werden", reuse_en "Failed to load lowpoly document", reuse_de "Lowpoly-Dokument konnte nicht geladen werden";
        failed_uv: native_en "Failed to load UV canvas", native_de "UV-Leinwand konnte nicht geladen werden", reuse_en "Failed to load UV canvas", reuse_de "UV-Leinwand konnte nicht geladen werden";
        surface_main: native_en "Model view", native_de "Modellansicht", reuse_en "Model view", reuse_de "Modellansicht";
        surface_uv: native_en "UV canvas", native_de "UV-Leinwand", reuse_en "UV canvas", reuse_de "UV-Leinwand";
        uv_view: native_en "UV View", native_de "UV-Ansicht", reuse_en "UV View", reuse_de "UV-Ansicht";
        uv_fit: native_en "Fit view", native_de "Ansicht einpassen", reuse_en "Fit view", reuse_de "Ansicht einpassen";
        uv_checker: native_en "Checker", native_de "Schachbrett", reuse_en "Checker", reuse_de "Schachbrett";
        uv_stretch: native_en "Stretch", native_de "Verzerrung", reuse_en "Stretch", reuse_de "Verzerrung";
        uv_pixel_snap: native_en "Snap to Pixels", native_de "Auf Pixel einrasten", reuse_en "Snap to Pixels", reuse_de "Auf Pixel einrasten";
        uv_select_island: native_en "Select Islands", native_de "Inseln auswählen", reuse_en "Select Islands", reuse_de "Inseln auswählen";
        uv_islands: native_en "Islands", native_de "Inseln", reuse_en "Islands", reuse_de "Inseln";
        uv_unwrap: native_en "Unwrap", native_de "Abwickeln", reuse_en "Unwrap", reuse_de "Abwickeln";
        uv_pack: native_en "Pack", native_de "Packen", reuse_en "Pack", reuse_de "Packen";
        uv_average: native_en "Average Scale", native_de "Größen angleichen", reuse_en "Average Scale", reuse_de "Größen angleichen";
        uv_margin: native_en "Margin (px)", native_de "Rand (px)", reuse_en "Margin (px)", reuse_de "Rand (px)";
        uv_pack_rotate: native_en "Rotate to Pack", native_de "Beim Packen drehen", reuse_en "Rotate to Pack", reuse_de "Beim Packen drehen";
        uv_seam_angle: native_en "Seam Angle", native_de "Nahtwinkel", reuse_en "Seam Angle", reuse_de "Nahtwinkel";
        uv_seams_by_angle: native_en "Seams by Angle", native_de "Nähte nach Winkel", reuse_en "Seams by Angle", reuse_de "Nähte nach Winkel";
        uv_projection: native_en "Projection", native_de "Projektion", reuse_en "Projection", reuse_de "Projektion";
        uv_project_box: native_en "Box", native_de "Quader", reuse_en "Box", reuse_de "Quader";
        uv_project_view: native_en "From View", native_de "Aus der Ansicht", reuse_en "From View", reuse_de "Aus der Ansicht";
        uv_project_camera: native_en "Camera", native_de "Kamera", reuse_en "Camera", reuse_de "Kamera";
        uv_model_source: native_en "Model window", native_de "Modellfenster", reuse_en "Model window", reuse_de "Modellfenster";
        uv_model_source_placeholder: native_en "Choose a model window", native_de "Modellfenster auswählen", reuse_en "Choose a model window", reuse_de "Modellfenster auswählen";
        uv_project_cylinder: native_en "Cylinder", native_de "Zylinder", reuse_en "Cylinder", reuse_de "Zylinder";
        uv_project_x: native_en "Planar X", native_de "Planar X", reuse_en "Planar X", reuse_de "Planar X";
        uv_project_y: native_en "Planar Y", native_de "Planar Y", reuse_en "Planar Y", reuse_de "Planar Y";
        uv_project_z: native_en "Planar Z", native_de "Planar Z", reuse_en "Planar Z", reuse_de "Planar Z";
        uv_transform: native_en "Transform", native_de "Transformieren", reuse_en "Transform", reuse_de "Transformieren";
        uv_move_u: native_en "Move U", native_de "Verschieben U", reuse_en "Move U", reuse_de "Verschieben U";
        uv_move_v: native_en "Move V", native_de "Verschieben V", reuse_en "Move V", reuse_de "Verschieben V";
        uv_angle: native_en "Angle", native_de "Winkel", reuse_en "Angle", reuse_de "Winkel";
        uv_scale_u: native_en "Scale U", native_de "Skalieren U", reuse_en "Scale U", reuse_de "Skalieren U";
        uv_scale_v: native_en "Scale V", native_de "Skalieren V", reuse_en "Scale V", reuse_de "Skalieren V";
        uv_apply: native_en "Apply", native_de "Anwenden", reuse_en "Apply", reuse_de "Anwenden";
        uv_mirror_u: native_en "Mirror U", native_de "U spiegeln", reuse_en "Mirror U", reuse_de "U spiegeln";
        uv_mirror_v: native_en "Mirror V", native_de "V spiegeln", reuse_en "Mirror V", reuse_de "V spiegeln";
        uv_snap: native_en "Snap Selection", native_de "Auswahl einrasten", reuse_en "Snap Selection", reuse_de "Auswahl einrasten";
        uv_align_left: native_en "Align Left", native_de "Links ausrichten", reuse_en "Align Left", reuse_de "Links ausrichten";
        uv_align_right: native_en "Align Right", native_de "Rechts ausrichten", reuse_en "Align Right", reuse_de "Rechts ausrichten";
        uv_align_top: native_en "Align Top", native_de "Oben ausrichten", reuse_en "Align Top", reuse_de "Oben ausrichten";
        uv_align_bottom: native_en "Align Bottom", native_de "Unten ausrichten", reuse_en "Align Bottom", reuse_de "Unten ausrichten";
        uv_align_center_u: native_en "Centre U", native_de "U zentrieren", reuse_en "Centre U", reuse_de "U zentrieren";
        uv_align_center_v: native_en "Centre V", native_de "V zentrieren", reuse_en "Centre V", reuse_de "V zentrieren";
        uv_distribute_u: native_en "Distribute U", native_de "In U verteilen", reuse_en "Distribute U", reuse_de "In U verteilen";
        uv_distribute_v: native_en "Distribute V", native_de "In V verteilen", reuse_en "Distribute V", reuse_de "In V verteilen";
        command_placeholder: native_en "Enter a mesh command", native_de "Netzbefehl eingeben", reuse_en "Enter a mesh command", reuse_de "Netzbefehl eingeben";
        eraser: native_en "Eraser", native_de "Radierer", reuse_en "Eraser", reuse_de "Radierer";
        fill: native_en "Fill", native_de "Füllen", reuse_en "Fill", reuse_de "Füllen";
        eyedropper: native_en "Eyedropper", native_de "Pipette", reuse_en "Eyedropper", reuse_de "Pipette";
        empty_hint: native_en "This scene is empty. Add a shape, import a model (or drop a file here), or open an example from the examples menu.", native_de "Diese Szene ist leer. Fügen Sie eine Form hinzu, importieren Sie ein Modell (oder ziehen Sie eine Datei hierher) oder öffnen Sie ein Beispiel aus dem Beispielmenü.", reuse_en "This scene is empty. Add a shape, import a model (or drop a file here), or open an example from the examples menu.", reuse_de "Diese Szene ist leer. Fügen Sie eine Form hinzu, importieren Sie ein Modell (oder ziehen Sie eine Datei hierher) oder öffnen Sie ein Beispiel aus dem Beispielmenü.";
        empty_add: native_en "Add a cube", native_de "Würfel hinzufügen", reuse_en "Add a cube", reuse_de "Würfel hinzufügen";
        empty_import: native_en "Import a model…", native_de "Modell importieren…", reuse_en "Import a model…", reuse_de "Modell importieren…";
        meshes: native_en "Meshes", native_de "Netze", reuse_en "Meshes", reuse_de "Netze";
        primitives: native_en "Primitives", native_de "Primitive", reuse_en "Primitives", reuse_de "Primitive";
        paint_layers: native_en "Paint Layers", native_de "Malebenen", reuse_en "Paint Layers", reuse_de "Malebenen";
        vertices: native_en "Vertices", native_de "Eckpunkte", reuse_en "Vertices", reuse_de "Eckpunkte";
        edges: native_en "Edges", native_de "Kanten", reuse_en "Edges", reuse_de "Kanten";
        faces: native_en "Faces", native_de "Flächen", reuse_en "Faces", reuse_de "Flächen";
        flip_normal: native_en "Flip normal", native_de "Normale umkehren", reuse_en "Flip normal", reuse_de "Normale umkehren";
        primitive_box: native_en "Cube", native_de "Würfel", reuse_en "Cube", reuse_de "Würfel";
        primitive_plane: native_en "Plane", native_de "Ebene", reuse_en "Plane", reuse_de "Ebene";
        primitive_cylinder: native_en "Cylinder", native_de "Zylinder", reuse_en "Cylinder", reuse_de "Zylinder";
        primitive_cone: native_en "Cone", native_de "Kegel", reuse_en "Cone", reuse_de "Kegel";
        primitive_ico_sphere: native_en "Ico Sphere", native_de "Ikosphäre", reuse_en "Ico Sphere", reuse_de "Ikosphäre";
        primitive_sphere: native_en "UV Sphere", native_de "UV-Kugel", reuse_en "UV Sphere", reuse_de "UV-Kugel";
        primitive_torus: native_en "Torus", native_de "Torus", reuse_en "Torus", reuse_de "Torus";
        primitive_pyramid: native_en "Pyramid", native_de "Pyramide", reuse_en "Pyramid", reuse_de "Pyramide";
        primitive_wedge: native_en "Wedge", native_de "Keil", reuse_en "Wedge", reuse_de "Keil";
        primitive_stairs: native_en "Stairs", native_de "Treppe", reuse_en "Stairs", reuse_de "Treppe";
        primitive_tube: native_en "Tube", native_de "Rohr", reuse_en "Tube", reuse_de "Rohr";
        object: native_en "Object", native_de "Objekt", reuse_en "Building component", reuse_de "Baukomponente";
        transform: native_en "Transform", native_de "Transformation", reuse_en "Transform", reuse_de "Transformation";
        utility_params: native_en "Utility Params", native_de "Werkzeugparameter", reuse_en "Utility Params", reuse_de "Werkzeugparameter";
        window_main: native_en "Model", native_de "Modell", reuse_en "Model", reuse_de "Modell";
        window_uv: native_en "UV", native_de "UV", reuse_en "UV", reuse_de "UV";
        name: native_en "Name", native_de "Name", reuse_en "Name", reuse_de "Name";
        smooth_shading: native_en "Smooth Shading", native_de "Weiche Schattierung", reuse_en "Smooth Shading", reuse_de "Weiche Schattierung";
        hide_object: native_en "Hide", native_de "Ausblenden", reuse_en "Hide", reuse_de "Ausblenden";
        show_object: native_en "Show", native_de "Einblenden", reuse_en "Show", reuse_de "Einblenden";
        lock_object: native_en "Lock", native_de "Sperren", reuse_en "Lock", reuse_de "Sperren";
        unlock_object: native_en "Unlock", native_de "Entsperren", reuse_en "Unlock", reuse_de "Entsperren";
        select_group: native_en "Select members", native_de "Mitglieder auswählen", reuse_en "Select members", reuse_de "Mitglieder auswählen";
        group_objects: native_en "Group", native_de "Gruppieren", reuse_en "Group", reuse_de "Gruppieren";
        ungroup: native_en "Ungroup", native_de "Gruppierung aufheben", reuse_en "Ungroup", reuse_de "Gruppierung aufheben";
        isolate: native_en "Isolate", native_de "Isolieren", reuse_en "Isolate", reuse_de "Isolieren";
        show_all: native_en "Show all", native_de "Alle einblenden", reuse_en "Show all", reuse_de "Alle einblenden";
        move_up: native_en "Move up", native_de "Nach oben", reuse_en "Move up", reuse_de "Nach oben";
        move_down: native_en "Move down", native_de "Nach unten", reuse_en "Move down", reuse_de "Nach unten";
        position: native_en "Position", native_de "Position", reuse_en "Position", reuse_de "Position";
        rotation: native_en "Rotation (degrees)", native_de "Drehung (Grad)", reuse_en "Rotation (degrees)", reuse_de "Drehung (Grad)";
        scale_factor: native_en "Scale", native_de "Skalierung", reuse_en "Scale", reuse_de "Skalierung";
        dimensions: native_en "Dimensions", native_de "Abmessungen", reuse_en "Dimensions", reuse_de "Abmessungen";
        statistics: native_en "Measurements", native_de "Messwerte", reuse_en "Measurements", reuse_de "Messwerte";
        triangles: native_en "Triangles", native_de "Dreiecke", reuse_en "Triangles", reuse_de "Dreiecke";
        surface_area: native_en "Surface area", native_de "Oberfläche", reuse_en "Surface area", reuse_de "Oberfläche";
        enclosed_volume: native_en "Volume", native_de "Volumen", reuse_en "Volume", reuse_de "Volumen";
        open_surface: native_en "Open surface", native_de "Offene Fläche", reuse_en "Open surface", reuse_de "Offene Fläche";
        decimal_mark: native_en ".", native_de ",", reuse_en ".", reuse_de ",";
        bounds: native_en "Bounds", native_de "Begrenzung", reuse_en "Bounds", reuse_de "Begrenzung";
        primitive_parameters: native_en "Primitive", native_de "Grundkörper", reuse_en "Primitive", reuse_de "Grundkörper";
        width: native_en "Width", native_de "Breite", reuse_en "Width", reuse_de "Breite";
        height: native_en "Height", native_de "Höhe", reuse_en "Height", reuse_de "Höhe";
        depth: native_en "Depth", native_de "Tiefe", reuse_en "Depth", reuse_de "Tiefe";
        radius: native_en "Radius", native_de "Radius", reuse_en "Radius", reuse_de "Radius";
        inner_radius: native_en "Inner radius", native_de "Innenradius", reuse_en "Inner radius", reuse_de "Innenradius";
        segments: native_en "Segments", native_de "Segmente", reuse_en "Segments", reuse_de "Segmente";
        rings: native_en "Rings", native_de "Ringe", reuse_en "Rings", reuse_de "Ringe";
        document_schema: native_en "Schema", native_de "Schema", reuse_en "Schema", reuse_de "Schema";
        no_active_object: native_en "No active object", native_de "Kein aktives Objekt", reuse_en "No active object", reuse_de "Kein aktives Objekt";
        selection: native_en "Selection", native_de "Auswahl", reuse_en "Selection", reuse_de "Auswahl";
        selection_mode: native_en "Selection Mode", native_de "Auswahlmodus", reuse_en "Selection Mode", reuse_de "Auswahlmodus";
        utility: native_en "Utility", native_de "Werkzeug", reuse_en "Utility", reuse_de "Werkzeug";
        selected: native_en "selected", native_de "ausgewählt", reuse_en "selected", reuse_de "ausgewählt";
        extrude: native_en "Extrude", native_de "Extrudieren", reuse_en "Extrude", reuse_de "Extrudieren";
        triangulate: native_en "Triangulate", native_de "Triangulieren", reuse_en "Triangulate", reuse_de "Triangulieren";
        extrude_distance: native_en "Extrude Distance", native_de "Extrusionsabstand", reuse_en "Extrude Distance", reuse_de "Extrusionsabstand";
        inset_amount: native_en "Inset Amount", native_de "Einzugsbetrag", reuse_en "Inset Amount", reuse_de "Einzugsbetrag";
        bevel_amount: native_en "Bevel Amount", native_de "Fasenbetrag", reuse_en "Bevel Amount", reuse_de "Fasenbetrag";
        bevel_segments: native_en "Bevel Segments", native_de "Fasensegmente", reuse_en "Bevel Segments", reuse_de "Fasensegmente";
        loop_cuts: native_en "Loop Cuts", native_de "Schleifenschnitte", reuse_en "Loop Cuts", reuse_de "Schleifenschnitte";
        decimate_ratio: native_en "Decimate Ratio", native_de "Dezimierungsverhältnis", reuse_en "Decimate Ratio", reuse_de "Dezimierungsverhältnis";
        snap_grid: native_en "Snap Grid", native_de "Rastergröße", reuse_en "Snap Grid", reuse_de "Rastergröße";
        mirror_axis: native_en "Mirror Axis", native_de "Spiegelachse", reuse_en "Mirror Axis", reuse_de "Spiegelachse";
        mirror_offset: native_en "Mirror Offset", native_de "Spiegelversatz", reuse_en "Mirror Offset", reuse_de "Spiegelversatz";
        mirror_object_origin: native_en "Mirror at Object Origin", native_de "Am Objektursprung spiegeln", reuse_en "Mirror at Object Origin", reuse_de "Am Objektursprung spiegeln";
        mirror_selection_centre: native_en "Mirror at Selection Centre", native_de "An der Auswahlmitte spiegeln", reuse_en "Mirror at Selection Centre", reuse_de "An der Auswahlmitte spiegeln";
        mirror_world_origin: native_en "Mirror at World Origin", native_de "Am Weltursprung spiegeln", reuse_en "Mirror at World Origin", reuse_de "Am Weltursprung spiegeln";
        brush_size: native_en "Brush Size", native_de "Pinselgröße", reuse_en "Brush Size", reuse_de "Pinselgröße";
        brush_opacity: native_en "Brush Opacity", native_de "Pinseldeckkraft", reuse_en "Brush Opacity", reuse_de "Pinseldeckkraft";
        brush_hardness: native_en "Brush Hardness", native_de "Pinselhärte", reuse_en "Brush Hardness", reuse_de "Pinselhärte";
        fill_group: native_en "Fill", native_de "Füllen", reuse_en "Fill", reuse_de "Füllen";
        fill_scope: native_en "Fill Area", native_de "Füllbereich", reuse_en "Fill Area", reuse_de "Füllbereich";
        fill_scope_color: native_en "Connected Colour", native_de "Zusammenhängende Farbe", reuse_en "Connected Colour", reuse_de "Zusammenhängende Farbe";
        fill_scope_face: native_en "Face", native_de "Fläche", reuse_en "Face", reuse_de "Fläche";
        fill_scope_island: native_en "UV Island", native_de "UV-Insel", reuse_en "UV Island", reuse_de "UV-Insel";
        fill_scope_object: native_en "Whole Object", native_de "Ganzes Objekt", reuse_en "Whole Object", reuse_de "Ganzes Objekt";
        fill_tolerance: native_en "Colour Tolerance", native_de "Farbtoleranz", reuse_en "Colour Tolerance", reuse_de "Farbtoleranz";
        layer_add: native_en "Add Layer", native_de "Ebene hinzufügen", reuse_en "Add Layer", reuse_de "Ebene hinzufügen";
        layer_duplicate: native_en "Duplicate", native_de "Duplizieren", reuse_en "Duplicate", reuse_de "Duplizieren";
        layer_delete: native_en "Delete", native_de "Löschen", reuse_en "Delete", reuse_de "Löschen";
        layer_up: native_en "Move Up", native_de "Nach oben", reuse_en "Move Up", reuse_de "Nach oben";
        layer_down: native_en "Move Down", native_de "Nach unten", reuse_en "Move Down", reuse_de "Nach unten";
        layer_merge: native_en "Merge Down", native_de "Nach unten zusammenführen", reuse_en "Merge Down", reuse_de "Nach unten zusammenführen";
        layer_clear: native_en "Clear", native_de "Leeren", reuse_en "Clear", reuse_de "Leeren";
        layer_show: native_en "Show", native_de "Einblenden", reuse_en "Show", reuse_de "Einblenden";
        layer_hide: native_en "Hide", native_de "Ausblenden", reuse_en "Hide", reuse_de "Ausblenden";
        layer_name: native_en "Layer Name", native_de "Ebenenname", reuse_en "Layer Name", reuse_de "Ebenenname";
        layer_opacity: native_en "Layer Opacity", native_de "Ebenendeckkraft", reuse_en "Layer Opacity", reuse_de "Ebenendeckkraft";
        layer_active: native_en "Active Layer", native_de "Aktive Ebene", reuse_en "Active Layer", reuse_de "Aktive Ebene";
        blend_mode: native_en "Blend mode", native_de "Mischmodus", reuse_en "Blend mode", reuse_de "Mischmodus";
        blend_normal: native_en "Normal", native_de "Normal", reuse_en "Normal", reuse_de "Normal";
        blend_multiply: native_en "Multiply", native_de "Multiplizieren", reuse_en "Multiply", reuse_de "Multiplizieren";
        blend_screen: native_en "Screen", native_de "Negativ multiplizieren", reuse_en "Screen", reuse_de "Negativ multiplizieren";
        blend_overlay: native_en "Overlay", native_de "Ineinanderkopieren", reuse_en "Overlay", reuse_de "Ineinanderkopieren";
        blend_add: native_en "Add", native_de "Addieren", reuse_en "Add", reuse_de "Addieren";
        blend_darken: native_en "Darken", native_de "Abdunkeln", reuse_en "Darken", reuse_de "Abdunkeln";
        blend_lighten: native_en "Lighten", native_de "Aufhellen", reuse_en "Lighten", reuse_de "Aufhellen";
        brush_spacing: native_en "Brush Spacing", native_de "Pinselabstand", reuse_en "Brush Spacing", reuse_de "Pinselabstand";
        paint_color: native_en "Colour", native_de "Farbe", reuse_en "Colour", reuse_de "Farbe";
        color_hex_code: native_en "Hex Code", native_de "Hexcode", reuse_en "Hex Code", reuse_de "Hexcode";
        color_swatch: native_en "Colour", native_de "Farbe", reuse_en "Colour", reuse_de "Farbe";
        color_palette: native_en "Palette", native_de "Farbpalette", reuse_en "Palette", reuse_de "Farbpalette";
        color_used: native_en "Document Colours", native_de "Dokumentfarben", reuse_en "Document Colours", reuse_de "Dokumentfarben";
        color_custom: native_en "Custom", native_de "Eigene Farbe", reuse_en "Custom", reuse_de "Eigene Farbe";
        color_black: native_en "Black", native_de "Schwarz", reuse_en "Black", reuse_de "Schwarz";
        color_white: native_en "White", native_de "Weiß", reuse_en "White", reuse_de "Weiß";
        color_red: native_en "Red", native_de "Rot", reuse_en "Red", reuse_de "Rot";
        color_orange: native_en "Orange", native_de "Orange", reuse_en "Orange", reuse_de "Orange";
        color_yellow: native_en "Yellow", native_de "Gelb", reuse_en "Yellow", reuse_de "Gelb";
        color_green: native_en "Green", native_de "Grün", reuse_en "Green", reuse_de "Grün";
        color_blue: native_en "Blue", native_de "Blau", reuse_en "Blue", reuse_de "Blau";
        color_purple: native_en "Purple", native_de "Violett", reuse_en "Purple", reuse_de "Violett";
        color_brown: native_en "Brown", native_de "Braun", reuse_en "Brown", reuse_de "Braun";
        color_grey: native_en "Grey", native_de "Grau", reuse_en "Grey", reuse_de "Grau";
        texture_export: native_en "Export PNG…", native_de "PNG exportieren…", reuse_en "Export PNG…", reuse_de "PNG exportieren…";
        texture_import: native_en "Import PNG as Layer…", native_de "PNG als Ebene importieren…", reuse_en "Import PNG as Layer…", reuse_de "PNG als Ebene importieren…";
        texture_size: native_en "Texture Size", native_de "Texturgröße", reuse_en "Texture Size", reuse_de "Texturgröße";
        brush_square: native_en "Square Brush", native_de "Quadratischer Pinsel", reuse_en "Square Brush", reuse_de "Quadratischer Pinsel";
        snap: native_en "Snap", native_de "Einrasten", reuse_en "Snap", reuse_de "Einrasten";
        smooth: native_en "Smooth", native_de "Glätten", reuse_en "Smooth", reuse_de "Glätten";
        show_edges: native_en "Show Edges", native_de "Kanten anzeigen", reuse_en "Show Edges", reuse_de "Kanten anzeigen";
        select: native_en "Select", native_de "Auswählen", reuse_en "Select", reuse_de "Auswählen";
        mesh: native_en "Mesh", native_de "Netz", reuse_en "Mesh", reuse_de "Netz";
        face: native_en "Face", native_de "Fläche", reuse_en "Face", reuse_de "Fläche";
        edge: native_en "Edge", native_de "Kante", reuse_en "Edge", reuse_de "Kante";
        vertex: native_en "Vertex", native_de "Eckpunkt", reuse_en "Vertex", reuse_de "Eckpunkt";
        rectangle: native_en "Rectangle", native_de "Rechteck", reuse_en "Rectangle", reuse_de "Rechteck";
        lasso: native_en "Lasso", native_de "Lasso", reuse_en "Lasso", reuse_de "Lasso";
        selective: native_en "Selective", native_de "Selektiv", reuse_en "Selective", reuse_de "Selektiv";
        additive: native_en "Additive", native_de "Additiv", reuse_en "Additive", reuse_de "Additiv";
        subtractive: native_en "Subtractive", native_de "Subtraktiv", reuse_en "Subtractive", reuse_de "Subtraktiv";
        invertive: native_en "Invertive", native_de "Invertierend", reuse_en "Invertive", reuse_de "Invertierend";
        brush_group: native_en "Brush", native_de "Pinsel", reuse_en "Brush", reuse_de "Pinsel";
        gumball: native_en "Gumball", native_de "Gumball", reuse_en "Gumball", reuse_de "Gumball";
        gumball_move: native_en "Move", native_de "Verschieben", reuse_en "Move", reuse_de "Verschieben";
        gumball_rotate: native_en "Rotate", native_de "Drehen", reuse_en "Rotate", reuse_de "Drehen";
        gumball_scale: native_en "Scale", native_de "Skalieren", reuse_en "Scale", reuse_de "Skalieren";
        inset: native_en "Inset", native_de "Einziehen", reuse_en "Inset", reuse_de "Einziehen";
        bevel: native_en "Bevel", native_de "Fasen", reuse_en "Bevel", reuse_de "Fasen";
        loop_cut: native_en "Loop Cut", native_de "Schleifenschnitt", reuse_en "Loop Cut", reuse_de "Schleifenschnitt";
        mirror: native_en "Mirror", native_de "Spiegeln", reuse_en "Mirror", reuse_de "Spiegeln";
        decimate: native_en "Decimate", native_de "Dezimieren", reuse_en "Decimate", reuse_de "Dezimieren";
        confirm: native_en "Confirm", native_de "Bestätigen", reuse_en "Confirm", reuse_de "Bestätigen";
        cancel: native_en "Cancel", native_de "Abbrechen", reuse_en "Cancel", reuse_de "Abbrechen";
        repeat_last: native_en "Repeat Last", native_de "Letzte wiederholen", reuse_en "Repeat Last", reuse_de "Letzte wiederholen";
        fewer_segments: native_en "Fewer Segments", native_de "Weniger Segmente", reuse_en "Fewer Segments", reuse_de "Weniger Segmente";
        more_segments: native_en "More Segments", native_de "Mehr Segmente", reuse_en "More Segments", reuse_de "Mehr Segmente";
        lasso_select: native_en "Lasso Select", native_de "Lassoauswahl", reuse_en "Lasso Select", reuse_de "Lassoauswahl";
        subdivide: native_en "Subdivide", native_de "Unterteilen", reuse_en "Subdivide", reuse_de "Unterteilen";
        merge: native_en "Merge by Distance", native_de "Nach Abstand verschmelzen", reuse_en "Merge by Distance", reuse_de "Nach Abstand verschmelzen";
        adjust_last: native_en "Adjust Last", native_de "Letzte anpassen", reuse_en "Adjust Last", reuse_de "Letzte anpassen";
        textured: native_en "Textured", native_de "Texturiert", reuse_en "Textured", reuse_de "Texturiert";
        solid: native_en "Solid", native_de "Einfarbig", reuse_en "Solid", reuse_de "Einfarbig";
        wireframe: native_en "Wireframe", native_de "Drahtgitter", reuse_en "Wireframe", reuse_de "Drahtgitter";
        xray: native_en "X-Ray", native_de "Röntgen", reuse_en "X-Ray", reuse_de "Röntgen";
        face_orientation: native_en "Face Orientation", native_de "Flächenorientierung", reuse_en "Face Orientation", reuse_de "Flächenorientierung";
        global_axes: native_en "Global Axes", native_de "Globale Achsen", reuse_en "Global Axes", reuse_de "Globale Achsen";
        local_axes: native_en "Local Axes", native_de "Lokale Achsen", reuse_en "Local Axes", reuse_de "Lokale Achsen";
        normal_axes: native_en "Normal Axes", native_de "Normalenachsen", reuse_en "Normal Axes", reuse_de "Normalenachsen";
        pivot_median: native_en "Pivot: Selection Centre", native_de "Drehpunkt: Auswahlmitte", reuse_en "Pivot: Selection Centre", reuse_de "Drehpunkt: Auswahlmitte";
        pivot_bounds: native_en "Pivot: Bounding Box Centre", native_de "Drehpunkt: Hüllquadermitte", reuse_en "Pivot: Bounding Box Centre", reuse_de "Drehpunkt: Hüllquadermitte";
        pivot_origin: native_en "Pivot: Object Origin", native_de "Drehpunkt: Objektursprung", reuse_en "Pivot: Object Origin", reuse_de "Drehpunkt: Objektursprung";
        pivot_last: native_en "Pivot: Last Selected", native_de "Drehpunkt: zuletzt gewählt", reuse_en "Pivot: Last Selected", reuse_de "Drehpunkt: zuletzt gewählt";
        pivot_world: native_en "Pivot: World Origin", native_de "Drehpunkt: Weltursprung", reuse_en "Pivot: World Origin", reuse_de "Drehpunkt: Weltursprung";
        select_through: native_en "Select Through", native_de "Durchwählen", reuse_en "Select Through", reuse_de "Durchwählen";
        snap_drag: native_en "Grid Snap", native_de "Rasterfang", reuse_en "Grid Snap", reuse_de "Rasterfang";
        frame_selection: native_en "Frame Selection", native_de "Auswahl einpassen", reuse_en "Frame Selection", reuse_de "Auswahl einpassen";
        frame_all: native_en "Frame All", native_de "Alles einpassen", reuse_en "Frame All", reuse_de "Alles einpassen";
        toggle_projection: native_en "Perspective / Orthographic", native_de "Perspektivisch / Orthografisch", reuse_en "Perspective / Orthographic", reuse_de "Perspektivisch / Orthografisch";
    }
}

/// 🗣️ Resolves labels from the OS-owned view context.
pub fn lowpoly_play_labels(view_state: &semio_plugin::ViewModel) -> &'static LowpolyLabels {
    semio_plugin::resolve_labels::<LowpolyLabels>(view_state)
}

/// 🗣️ Resolves a primitive catalogue entry's display label from its stable kind; unknown kinds fall
/// back to the catalog's native English text.
pub fn primitive_catalog_label(kind: &str, fallback_label: &'static str, labels: &LowpolyLabels) -> semio_ui_locale::Label {
    match kind {
        "box" => labels.primitive_box.into(),
        "plane" => labels.primitive_plane.into(),
        "cylinder" => labels.primitive_cylinder.into(),
        "cone" => labels.primitive_cone.into(),
        "ico_sphere" => labels.primitive_ico_sphere.into(),
        "sphere" => labels.primitive_sphere.into(),
        "torus" => labels.primitive_torus.into(),
        "pyramid" => labels.primitive_pyramid.into(),
        "wedge" => labels.primitive_wedge.into(),
        "stairs" => labels.primitive_stairs.into(),
        "tube" => labels.primitive_tube.into(),
        _ => semio_ui_locale::Label::data(fallback_label),
    }
}
//#endregion 🔖️Labels
