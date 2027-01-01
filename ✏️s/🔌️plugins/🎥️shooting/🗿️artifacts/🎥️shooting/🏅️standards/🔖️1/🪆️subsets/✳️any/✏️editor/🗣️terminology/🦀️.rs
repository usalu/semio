//! 🗣️ Shooting play app — the single `app_labels!` block plus the locale resolver every taxonomy node
//! reaches for. Deliberately ONE block for the whole app (never split per window/panel): the macro's
//! value is that every locale combination is compile-checked in one place.

//#region 🔖️Labels
// 🗣️ Complete UI label set for the shooting app; one field per label makes every locale combination
// compile-checked. (A plain `//` comment, not `///`: rustdoc does not generate documentation for macro
// invocations, so a doc comment here is dead and clippy/rustc flag it as unused.)
semio_ui_locale::app_labels! {
    pub struct ShootingLabels {
        shot_framing: native_en "Framing", native_de "Bildausschnitt", reuse_en "Framing", reuse_de "Bildausschnitt";
        shot_framing_scene: native_en "Follow scene", native_de "Szeneneinstellung", reuse_en "Follow scene", reuse_de "Szeneneinstellung";
        shot_framing_fit: native_en "Fit model", native_de "Modell einpassen", reuse_en "Fit model", reuse_de "Modell einpassen";
        shot_framing_manual: native_en "Manual", native_de "Manuell", reuse_en "Manual", reuse_de "Manuell";
        drawing_projection: native_en "Projection", native_de "Projektion", reuse_en "Projection", reuse_de "Projektion";
        drawing_perspective: native_en "Perspective", native_de "Perspektivisch", reuse_en "Perspective", reuse_de "Perspektivisch";
        drawing_orthographic: native_en "Orthographic", native_de "Orthografisch", reuse_en "Orthographic", reuse_de "Orthografisch";
        eye_x: native_en "Camera position X (m)", native_de "Kameraposition X (m)", reuse_en "Camera position X (m)", reuse_de "Kameraposition X (m)";
        eye_y: native_en "Camera position Y (m)", native_de "Kameraposition Y (m)", reuse_en "Camera position Y (m)", reuse_de "Kameraposition Y (m)";
        eye_z: native_en "Camera position Z (m)", native_de "Kameraposition Z (m)", reuse_en "Camera position Z (m)", reuse_de "Kameraposition Z (m)";
        target_x: native_en "Camera target X (m)", native_de "Kameraziel X (m)", reuse_en "Camera target X (m)", reuse_de "Kameraziel X (m)";
        target_y: native_en "Camera target Y (m)", native_de "Kameraziel Y (m)", reuse_en "Camera target Y (m)", reuse_de "Kameraziel Y (m)";
        target_z: native_en "Camera target Z (m)", native_de "Kameraziel Z (m)", reuse_en "Camera target Z (m)", reuse_de "Kameraziel Z (m)";
        up_x: native_en "Camera up X", native_de "Kamera-Hochachse X", reuse_en "Camera up X", reuse_de "Kamera-Hochachse X";
        up_y: native_en "Camera up Y", native_de "Kamera-Hochachse Y", reuse_en "Camera up Y", reuse_de "Kamera-Hochachse Y";
        up_z: native_en "Camera up Z", native_de "Kamera-Hochachse Z", reuse_en "Camera up Z", reuse_de "Kamera-Hochachse Z";
        drawing_zoom: native_en "Zoom (×)", native_de "Zoom (×)", reuse_en "Zoom (×)", reuse_de "Zoom (×)";
        drawing_fov: native_en "Perspective field of view (°)", native_de "Perspektivischer Bildwinkel (°)", reuse_en "Perspective field of view (°)", reuse_de "Perspektivischer Bildwinkel (°)";
        section_cut: native_en "Section cut", native_de "Schnitt", reuse_en "Section cut", reuse_de "Schnitt";
        section_plane: native_en "Cut plane", native_de "Schnittebene", reuse_en "Cut plane", reuse_de "Schnittebene";
        section_choose: native_en "Choose a cut", native_de "Schnitt wählen", reuse_en "Choose a cut", reuse_de "Schnitt wählen";
        section_horizontal: native_en "Plan (1 m above the lowest point)", native_de "Grundriss (1 m über dem tiefsten Punkt)", reuse_en "Plan (1 m above the lowest point)", reuse_de "Grundriss (1 m über dem tiefsten Punkt)";
        section_vertical_x: native_en "Vertical cut along X", native_de "Vertikalschnitt entlang X", reuse_en "Vertical cut along X", reuse_de "Vertikalschnitt entlang X";
        section_vertical_y: native_en "Vertical cut along Y", native_de "Vertikalschnitt entlang Y", reuse_en "Vertical cut along Y", reuse_de "Vertikalschnitt entlang Y";
        section_remove: native_en "Remove cut", native_de "Schnitt entfernen", reuse_en "Remove cut", reuse_de "Schnitt entfernen";
        section_hatch: native_en "Hatch", native_de "Schraffur", reuse_en "Hatch", reuse_de "Schraffur";
        hatch_none: native_en "None", native_de "Keine", reuse_en "None", reuse_de "Keine";
        hatch_solid: native_en "Solid", native_de "Vollfläche", reuse_en "Solid", reuse_de "Vollfläche";
        hatch_lines: native_en "Lines", native_de "Linien", reuse_en "Lines", reuse_de "Linien";
        hatch_cross: native_en "Crossed lines", native_de "Kreuzschraffur", reuse_en "Crossed lines", reuse_de "Kreuzschraffur";
        section_fill: native_en "Cut face color (empty darkens the material)", native_de "Schnittflächenfarbe (leer dunkelt das Material ab)", reuse_en "Cut face color (empty darkens the material)", reuse_de "Schnittflächenfarbe (leer dunkelt das Material ab)";
        section_width: native_en "Cut outline width (px, empty for twice the outline)", native_de "Schnittlinienbreite (px, leer für doppelten Umriss)", reuse_en "Cut outline width (px, empty for twice the outline)", reuse_de "Schnittlinienbreite (px, leer für doppelten Umriss)";
        section_origin_x: native_en "Cut point X (m)", native_de "Schnittpunkt X (m)", reuse_en "Cut point X (m)", reuse_de "Schnittpunkt X (m)";
        section_origin_y: native_en "Cut point Y (m)", native_de "Schnittpunkt Y (m)", reuse_en "Cut point Y (m)", reuse_de "Schnittpunkt Y (m)";
        section_origin_z: native_en "Cut point Z (m)", native_de "Schnittpunkt Z (m)", reuse_en "Cut point Z (m)", reuse_de "Schnittpunkt Z (m)";
        section_normal_x: native_en "Removed direction X", native_de "Entfernte Richtung X", reuse_en "Removed direction X", reuse_de "Entfernte Richtung X";
        section_normal_y: native_en "Removed direction Y", native_de "Entfernte Richtung Y", reuse_en "Removed direction Y", reuse_de "Entfernte Richtung Y";
        section_normal_z: native_en "Removed direction Z", native_de "Entfernte Richtung Z", reuse_en "Removed direction Z", reuse_de "Entfernte Richtung Z";
        drawing_section: native_en "Lines and fills", native_de "Linien und Füllungen", reuse_en "Lines and fills", reuse_de "Linien und Füllungen";
        drawing_fill_color: native_en "Fill color (empty for material)", native_de "Füllfarbe (leer für Material)", reuse_en "Fill color (empty for material)", reuse_de "Füllfarbe (leer für Material)";
        drawing_fill_opacity: native_en "Fill opacity", native_de "Deckkraft der Füllung", reuse_en "Fill opacity", reuse_de "Deckkraft der Füllung";
        drawing_live: native_en "Scene camera", native_de "Szenenkamera", reuse_en "Scene camera", reuse_de "Szenenkamera";
        drawing_saved: native_en "Shot camera", native_de "Aufnahmekamera", reuse_en "Shot camera", reuse_de "Aufnahmekamera";
        drawing_background: native_en "Background layer", native_de "Hintergrundebene", reuse_en "Background layer", reuse_de "Hintergrundebene";
        drawing_fill: native_en "Face fills", native_de "Flächenfüllungen", reuse_en "Face fills", reuse_de "Flächenfüllungen";
        drawing_visible_lines: native_en "Visible lines", native_de "Sichtbare Linien", reuse_en "Visible lines", reuse_de "Sichtbare Linien";
        drawing_hidden_lines: native_en "Hidden lines", native_de "Verdeckte Linien", reuse_en "Hidden lines", reuse_de "Verdeckte Linien";
        drawing_outline_lines: native_en "Outline", native_de "Umriss", reuse_en "Outline", reuse_de "Umriss";
        drawing_visible_color: native_en "Visible line color", native_de "Farbe sichtbarer Linien", reuse_en "Visible line color", reuse_de "Farbe sichtbarer Linien";
        drawing_hidden_color: native_en "Hidden line color", native_de "Farbe verdeckter Linien", reuse_en "Hidden line color", reuse_de "Farbe verdeckter Linien";
        drawing_outline_color: native_en "Outline color", native_de "Umrissfarbe", reuse_en "Outline color", reuse_de "Umrissfarbe";
        drawing_visible_width: native_en "Visible line width (px)", native_de "Sichtbare Linienbreite (px)", reuse_en "Visible line width (px)", reuse_de "Sichtbare Linienbreite (px)";
        drawing_hidden_width: native_en "Hidden line width (px)", native_de "Verdeckte Linienbreite (px)", reuse_en "Hidden line width (px)", reuse_de "Verdeckte Linienbreite (px)";
        drawing_outline_width: native_en "Outline width (px)", native_de "Umrissbreite (px)", reuse_en "Outline width (px)", reuse_de "Umrissbreite (px)";
        drawing_line_easing: native_en "Corner radius (px)", native_de "Eckenradius (px)", reuse_en "Corner radius (px)", reuse_de "Eckenradius (px)";
        drawing_crease_angle: native_en "Crease angle (°)", native_de "Knickwinkel (°)", reuse_en "Crease angle (°)", reuse_de "Knickwinkel (°)";
        drawing_intersection_lines: native_en "Intersection lines", native_de "Durchdringungslinien", reuse_en "Intersection lines", reuse_de "Durchdringungslinien";
        drawing_fill_style: native_en "Fill style", native_de "Füllstil", reuse_en "Fill style", reuse_de "Füllstil";
        fill_style_shaded: native_en "Shaded", native_de "Schattiert", reuse_en "Shaded", reuse_de "Schattiert";
        fill_style_flat: native_en "Flat", native_de "Flach", reuse_en "Flat", reuse_de "Flach";
        fill_style_tones: native_en "Tones", native_de "Tonstufen", reuse_en "Tones", reuse_de "Tonstufen";
        drawing_fill_tones: native_en "Number of tones (2–16)", native_de "Anzahl Tonstufen (2–16)", reuse_en "Number of tones (2–16)", reuse_de "Anzahl Tonstufen (2–16)";
        shot_sources: native_en "Source models", native_de "Quellmodelle", reuse_en "Source models", reuse_de "Quellmodelle";
        shot_source_mode: native_en "Model selection", native_de "Modellauswahl", reuse_en "Model selection", reuse_de "Modellauswahl";
        shot_source_active: native_en "Follow active model", native_de "Aktives Modell verwenden", reuse_en "Follow active model", reuse_de "Aktives Modell verwenden";
        shot_source_selection: native_en "Choose models for this shot", native_de "Modelle für diese Aufnahme wählen", reuse_en "Choose models for this shot", reuse_de "Modelle für diese Aufnahme wählen";
        shot_source_include: native_en "Include in drawing", native_de "In Zeichnung aufnehmen", reuse_en "Include in drawing", reuse_de "In Zeichnung aufnehmen";
        shot_source_order: native_en "Drawing order", native_de "Zeichnungsreihenfolge", reuse_en "Drawing order", reuse_de "Zeichnungsreihenfolge";
        shot_source_reset_opacity: native_en "Reset face opacity", native_de "Flächendeckkraft zurücksetzen", reuse_en "Reset face opacity", reuse_de "Flächendeckkraft zurücksetzen";
        shot_source_role: native_en "Contribution", native_de "Funktion", reuse_en "Contribution", reuse_de "Funktion";
        shot_source_subject: native_en "Model", native_de "Modell", reuse_en "Model", reuse_de "Modell";
        shot_source_cutter: native_en "Cutter", native_de "Schneidkörper", reuse_en "Cutter", reuse_de "Schneidkörper";
        drawing_layers: native_en "Layers", native_de "Ebenen", reuse_en "Layers", reuse_de "Ebenen";
        drawing_layer_mappings: native_en "Layer styles", native_de "Ebenenstile", reuse_en "Layer styles", reuse_de "Ebenenstile";
        drawing_layer_orphans: native_en "Not in this model", native_de "Nicht in diesem Modell", reuse_en "Not in this model", reuse_de "Nicht in diesem Modell";
        layer_reading: native_en "Reading layers from the scene view…", native_de "Ebenen werden aus der Szenenansicht gelesen…", reuse_en "Reading layers from the scene view…", reuse_de "Ebenen werden aus der Szenenansicht gelesen…";
        layer_none: native_en "The model has no named layers", native_de "Das Modell hat keine benannten Ebenen", reuse_en "The model has no named layers", reuse_de "Das Modell hat keine benannten Ebenen";
        layer_truncated: native_en "Only the first layers of this model are listed", native_de "Nur die ersten Ebenen dieses Modells sind aufgeführt", reuse_en "Only the first layers of this model are listed", reuse_de "Nur die ersten Ebenen dieses Modells sind aufgeführt";
        layer_merge: native_en "Merge into", native_de "Zusammenführen mit", reuse_en "Merge into", reuse_de "Zusammenführen mit";
        layer_own: native_en "Own layer", native_de "Eigene Ebene", reuse_en "Own layer", reuse_de "Eigene Ebene";
        layer_opacity: native_en "Face opacity", native_de "Flächendeckkraft", reuse_en "Face opacity", reuse_de "Flächendeckkraft";
    layer_mapping_reset: native_en "Reset layer", native_de "Ebene zurücksetzen", reuse_en "Reset layer", reuse_de "Ebene zurücksetzen";
        layer_mapping_remove: native_en "Remove mapping", native_de "Zuordnung entfernen", reuse_en "Remove mapping", reuse_de "Zuordnung entfernen";
        layer_target: native_en "Target layer (empty to keep the name)", native_de "Zielebene (leer behält den Namen)", reuse_en "Target layer (empty to keep the name)", reuse_de "Zielebene (leer behält den Namen)";
        layer_color: native_en "Line color (empty to keep)", native_de "Linienfarbe (leer behält sie)", reuse_en "Line color (empty to keep)", reuse_de "Linienfarbe (leer behält sie)";
        layer_width: native_en "Line width in px (empty to keep)", native_de "Linienbreite in px (leer behält sie)", reuse_en "Line width in px (empty to keep)", reuse_de "Linienbreite in px (leer behält sie)";
        layer_fill_color: native_en "Fill color (empty to keep)", native_de "Füllfarbe (leer behält sie)", reuse_en "Fill color (empty to keep)", reuse_de "Füllfarbe (leer behält sie)";
        layer_visible: native_en "Visible", native_de "Sichtbar", reuse_en "Visible", reuse_de "Sichtbar";
        drawing_enabled: native_en "On", native_de "Ein", reuse_en "On", reuse_de "Ein";
        drawing_disabled: native_en "Off", native_de "Aus", reuse_en "Off", reuse_de "Aus";
        inspection_title: native_en "Inspection", native_de "Inspektion", reuse_en "Inspection", reuse_de "Inspektion";
        shots: native_en "Shots", native_de "Aufnahmen", reuse_en "Shots", reuse_de "Aufnahmen";
        assets: native_en "Assets", native_de "Objekte", reuse_en "Assets", reuse_de "Objekte";
        add_shot: native_en "Add Shot", native_de "Aufnahme hinzufügen", reuse_en "Add Shot", reuse_de "Aufnahme hinzufügen";
        add_asset: native_en "Add Asset", native_de "Objekt hinzufügen", reuse_en "Add Asset", reuse_de "Objekt hinzufügen";
        svg_rectangle: native_en "SVG Rectangle", native_de "SVG Rechteck", reuse_en "SVG Rectangle", reuse_de "SVG Rechteck";
        png_rectangle: native_en "PNG Rectangle", native_de "PNG Rechteck", reuse_en "PNG Rectangle", reuse_de "PNG Rechteck";
        svg_ellipse: native_en "SVG Ellipse", native_de "SVG Ellipse", reuse_en "SVG Ellipse", reuse_de "SVG Ellipse";
        png_ellipse: native_en "PNG Ellipse", native_de "PNG Ellipse", reuse_en "PNG Ellipse", reuse_de "PNG Ellipse";
        a4_drawing: native_en "A4 drawing (SVG, landscape)", native_de "A4-Zeichnung (SVG, Querformat)", reuse_en "A4 drawing (SVG, landscape)", reuse_de "A4-Zeichnung (SVG, Querformat)";
        model_asset: native_en "Import 3D model…", native_de "3D-Modell importieren …", reuse_en "Import 3D model…", reuse_de "3D-Modell importieren …";
        import_brep: native_en "Import BRep…", native_de "BRep importieren …", reuse_en "Import BRep…", reuse_de "BRep importieren …";
        shot: native_en "Shot", native_de "Aufnahme", reuse_en "Shot", reuse_de "Aufnahme";
        active_row: native_en "Active", native_de "Aktiv", reuse_en "Active", reuse_de "Aktiv";
        select_shot: native_en "Add to or remove from selection", native_de "Zur Auswahl hinzufügen oder entfernen", reuse_en "Add to or remove from selection", reuse_de "Zur Auswahl hinzufügen oder entfernen";
        selected_shots: native_en "Selected shots", native_de "Ausgewählte Aufnahmen", reuse_en "Selected shots", reuse_de "Ausgewählte Aufnahmen";
        duplicate_shots: native_en "Duplicate", native_de "Duplizieren", reuse_en "Duplicate", reuse_de "Duplizieren";
        move_shots_up: native_en "Move up", native_de "Nach oben", reuse_en "Move up", reuse_de "Nach oben";
        move_shots_down: native_en "Move down", native_de "Nach unten", reuse_en "Move down", reuse_de "Nach unten";
        delete_shot: native_en "Delete shot", native_de "Aufnahme löschen", reuse_en "Delete shot", reuse_de "Aufnahme löschen";
        asset: native_en "Asset", native_de "Objekt", reuse_en "Asset", reuse_de "Objekt";
        camera_label_placeholder: native_en "Camera label", native_de "Kamera-Bezeichnung", reuse_en "Camera label", reuse_de "Kamera-Bezeichnung";
        load_camera: native_en "Load camera", native_de "Kamera laden", reuse_en "Load camera", reuse_de "Kamera laden";
        shot_label_placeholder: native_en "Shot label", native_de "Aufnahme-Bezeichnung", reuse_en "Shot label", reuse_de "Aufnahme-Bezeichnung";
        no_shot: native_en "No shot", native_de "Keine Aufnahme", reuse_en "No shot", reuse_de "Keine Aufnahme";
        format_select_label: native_en "Format", native_de "Format", reuse_en "Format", reuse_de "Format";
        shape_select_label: native_en "Shape", native_de "Form", reuse_en "Shape", reuse_de "Form";
        format_svg: native_en "SVG", native_de "SVG", reuse_en "SVG", reuse_de "SVG";
        format_png: native_en "PNG", native_de "PNG", reuse_en "PNG", reuse_de "PNG";
        shape_rectangle: native_en "Rectangle", native_de "Rechteck", reuse_en "Rectangle", reuse_de "Rechteck";
        shape_ellipse: native_en "Ellipse", native_de "Ellipse", reuse_en "Ellipse", reuse_de "Ellipse";
        window_scene: native_en "Scene", native_de "Szene", reuse_en "Scene", reuse_de "Szene";
        window_icon: native_en "Drawing", native_de "Zeichnung", reuse_en "Drawing", reuse_de "Zeichnung";
        measure_center_model: native_en "Center Model", native_de "Modell zentrieren", reuse_en "Center Model", reuse_de "Modell zentrieren";
        measure_sun: native_en "Sun", native_de "Sonne", reuse_en "Sun", reuse_de "Sonne";
        measure_sun_azimuth: native_en "Sun Azimuth", native_de "Sonnenazimut", reuse_en "Sun Azimuth", reuse_de "Sonnenazimut";
        measure_sun_elevation: native_en "Sun Elevation", native_de "Sonnenhöhe", reuse_en "Sun Elevation", reuse_de "Sonnenhöhe";
        measure_sun_intensity: native_en "Sun Intensity", native_de "Sonnenintensität", reuse_en "Sun Intensity", reuse_de "Sonnenintensität";
        measure_ambient: native_en "Ambient", native_de "Umgebungslicht", reuse_en "Ambient", reuse_de "Umgebungslicht";
        measure_shadow: native_en "Shadow", native_de "Schatten", reuse_en "Shadow", reuse_de "Schatten";
        measure_shadow_softness: native_en "Shadow softness", native_de "Schattenweichheit", reuse_en "Shadow softness", reuse_de "Schattenweichheit";
        measure_shadow_opacity: native_en "Shadow opacity", native_de "Schattendeckkraft", reuse_en "Shadow opacity", reuse_de "Schattendeckkraft";
        measure_roughness: native_en "Roughness", native_de "Rauheit", reuse_en "Roughness", reuse_de "Rauheit";
        field_label: native_en "Name", native_de "Name", reuse_en "Name", reuse_de "Name";
        field_format: native_en "Format", native_de "Format", reuse_en "Format", reuse_de "Format";
        field_shape: native_en "Shape", native_de "Form", reuse_en "Shape", reuse_de "Form";
        field_sheet_size: native_en "Sheet size", native_de "Blattgröße", reuse_en "Sheet size", reuse_de "Blattgröße";
        sheet_portrait: native_en "portrait", native_de "Hochformat", reuse_en "portrait", reuse_de "Hochformat";
        sheet_landscape: native_en "landscape", native_de "Querformat", reuse_en "landscape", reuse_de "Querformat";
        camera_framed_note: native_en "Framed automatically: set Framing to Manual to edit position, target and zoom.", native_de "Automatisch eingepasst: Für Position, Ziel und Zoom den Bildausschnitt auf Manuell stellen.", reuse_en "Framed automatically: set Framing to Manual to edit position, target and zoom.", reuse_de "Automatisch eingepasst: Für Position, Ziel und Zoom den Bildausschnitt auf Manuell stellen.";
        field_width: native_en "Width (px)", native_de "Breite (px)", reuse_en "Width (px)", reuse_de "Breite (px)";
        field_height: native_en "Height (px)", native_de "Höhe (px)", reuse_en "Height (px)", reuse_de "Höhe (px)";
        field_width_mm: native_en "Width (mm)", native_de "Breite (mm)", reuse_en "Width (mm)", reuse_de "Breite (mm)";
        field_height_mm: native_en "Height (mm)", native_de "Höhe (mm)", reuse_en "Height (mm)", reuse_de "Höhe (mm)";
        field_resolution: native_en "Resolution (dpi)", native_de "Auflösung (dpi)", reuse_en "Resolution (dpi)", reuse_de "Auflösung (dpi)";
        field_scale: native_en "Scale 1 : n (empty fits)", native_de "Maßstab 1 : n (leer passt ein)", reuse_en "Scale 1 : n (empty fits)", reuse_de "Maßstab 1 : n (leer passt ein)";
        field_scale_perspective: native_en "Scale 1 : n (no effect in perspective)", native_de "Maßstab 1 : n (in Perspektive ohne Wirkung)", reuse_en "Scale 1 : n (no effect in perspective)", reuse_de "Maßstab 1 : n (in Perspektive ohne Wirkung)";
        mixed: native_en "mixed", native_de "gemischt", reuse_en "mixed", reuse_de "gemischt";
        shot_style: native_en "Drawing style", native_de "Zeichenstil", reuse_en "Drawing style", reuse_de "Zeichenstil";
        style_preset: native_en "Style preset", native_de "Stilvorlage", reuse_en "Style preset", reuse_de "Stilvorlage";
        style_custom: native_en "Custom", native_de "Benutzerdefiniert", reuse_en "Custom", reuse_de "Benutzerdefiniert";
        style_line_drawing: native_en "Line drawing", native_de "Strichzeichnung", reuse_en "Line drawing", reuse_de "Strichzeichnung";
        style_dashed_hidden: native_en "Hidden lines dashed", native_de "Verdeckte Kanten gestrichelt", reuse_en "Hidden lines dashed", reuse_de "Verdeckte Kanten gestrichelt";
        style_hidden_line: native_en "Hidden lines removed", native_de "Ohne verdeckte Kanten", reuse_en "Hidden lines removed", reuse_de "Ohne verdeckte Kanten";
        style_copy_from: native_en "Copy style from", native_de "Stil übernehmen von", reuse_en "Copy style from", reuse_de "Stil übernehmen von";
        style_copy_choose: native_en "Choose a shot", native_de "Aufnahme wählen", reuse_en "Choose a shot", reuse_de "Aufnahme wählen";
        field_name: native_en "Name", native_de "Name", reuse_en "Name", reuse_de "Name";
        field_url: native_en "URL", native_de "URL", reuse_en "URL", reuse_de "URL";
        camera_views: native_en "Camera views", native_de "Kameraansichten", reuse_en "Camera views", reuse_de "Kameraansichten";
        scene_view: native_en "Scene view", native_de "Szenenansicht", reuse_en "Scene view", reuse_de "Szenenansicht";
        shot_view: native_en "Shot view", native_de "Aufnahmeansicht", reuse_en "Shot view", reuse_de "Aufnahmeansicht";
        view_choose: native_en "Choose a view", native_de "Ansicht wählen", reuse_en "Choose a view", reuse_de "Ansicht wählen";
        view_top: native_en "Top", native_de "Oben", reuse_en "Top", reuse_de "Oben";
        view_bottom: native_en "Bottom", native_de "Unten", reuse_en "Bottom", reuse_de "Unten";
        view_front: native_en "Front", native_de "Vorne", reuse_en "Front", reuse_de "Vorne";
        view_back: native_en "Back", native_de "Hinten", reuse_en "Back", reuse_de "Hinten";
        view_left: native_en "Left", native_de "Links", reuse_en "Left", reuse_de "Links";
        view_right: native_en "Right", native_de "Rechts", reuse_en "Right", reuse_de "Rechts";
        view_isometric: native_en "Isometric", native_de "Isometrisch", reuse_en "Isometric", reuse_de "Isometrisch";
        view_perspective: native_en "Perspective", native_de "Perspektive", reuse_en "Perspective", reuse_de "Perspektive";
        use_current_view: native_en "Use current view", native_de "Aktuelle Ansicht übernehmen", reuse_en "Use current view", reuse_de "Aktuelle Ansicht übernehmen";
        view_through_shot: native_en "View through shot", native_de "Durch Aufnahme blicken", reuse_en "View through shot", reuse_de "Durch Aufnahme blicken";
        asset_position_x: native_en "Position X", native_de "Position X", reuse_en "Position X", reuse_de "Position X";
        asset_position_y: native_en "Position Y", native_de "Position Y", reuse_en "Position Y", reuse_de "Position Y";
        asset_position_z: native_en "Position Z", native_de "Position Z", reuse_en "Position Z", reuse_de "Position Z";
        asset_scale_x: native_en "Scale X", native_de "Skalierung X", reuse_en "Scale X", reuse_de "Skalierung X";
        asset_scale_y: native_en "Scale Y", native_de "Skalierung Y", reuse_en "Scale Y", reuse_de "Skalierung Y";
        asset_scale_z: native_en "Scale Z", native_de "Skalierung Z", reuse_en "Scale Z", reuse_de "Skalierung Z";
        asset_name: native_en "Asset name", native_de "Objektname", reuse_en "Asset name", reuse_de "Objektname";
        replace_model: native_en "Replace model…", native_de "Modell ersetzen …", reuse_en "Replace model…", reuse_de "Modell ersetzen …";
        replace_with_brep: native_en "Replace with BRep…", native_de "Durch BRep ersetzen …", reuse_en "Replace with BRep…", reuse_de "Durch BRep ersetzen …";
        model_unsupported: native_en "\"{name}\" is not a model this app reads. Use GLB, glTF, OBJ, STL or PLY.", native_de "„{name}“ ist kein Modell, das diese App liest. Verwenden Sie GLB, glTF, OBJ, STL oder PLY.", reuse_en "\"{name}\" is not a model this app reads. Use GLB, glTF, OBJ, STL or PLY.", reuse_de "„{name}“ ist kein Modell, das diese App liest. Verwenden Sie GLB, glTF, OBJ, STL oder PLY.";
        model_damaged: native_en "\"{name}\" was not imported: the file is damaged or incomplete.", native_de "„{name}“ wurde nicht importiert: Die Datei ist beschädigt oder unvollständig.", reuse_en "\"{name}\" was not imported: the file is damaged or incomplete.", reuse_de "„{name}“ wurde nicht importiert: Die Datei ist beschädigt oder unvollständig.";
        model_damaged_at_line: native_en "\"{name}\" was not imported: line {line} is damaged or incomplete.", native_de "„{name}“ wurde nicht importiert: Zeile {line} ist beschädigt oder unvollständig.", reuse_en "\"{name}\" was not imported: line {line} is damaged or incomplete.", reuse_de "„{name}“ wurde nicht importiert: Zeile {line} ist beschädigt oder unvollständig.";
        model_needs_file: native_en "\"{name}\" needs the separate file \"{file}\". Export it as one .glb, or as a .gltf with embedded data.", native_de "„{name}“ benötigt die separate Datei „{file}“. Exportieren Sie das Modell als einzelne .glb oder als .gltf mit eingebetteten Daten.", reuse_en "\"{name}\" needs the separate file \"{file}\". Export it as one .glb, or as a .gltf with embedded data.", reuse_de "„{name}“ benötigt die separate Datei „{file}“. Exportieren Sie das Modell als einzelne .glb oder als .gltf mit eingebetteten Daten.";
        model_without_geometry: native_en "\"{name}\" contains no surfaces or lines.", native_de "„{name}“ enthält weder Flächen noch Linien.", reuse_en "\"{name}\" contains no surfaces or lines.", reuse_de "„{name}“ enthält weder Flächen noch Linien.";
        model_too_large_to_store: native_en "\"{name}\" is larger than {limit} MiB after conversion. Reduce its triangles and import it again.", native_de "„{name}“ ist nach der Umwandlung größer als {limit} MiB. Verringern Sie die Dreiecke und importieren Sie es erneut.", reuse_en "\"{name}\" is larger than {limit} MiB after conversion. Reduce its triangles and import it again.", reuse_de "„{name}“ ist nach der Umwandlung größer als {limit} MiB. Verringern Sie die Dreiecke und importieren Sie es erneut.";
        model_read_as_millimetres: native_en "\"{name}\" was read as millimetres with Z up, because STL files state no unit.", native_de "„{name}“ wurde in Millimetern mit Z nach oben gelesen, da STL-Dateien keine Einheit angeben.", reuse_en "\"{name}\" was read as millimetres with Z up, because STL files state no unit.", reuse_de "„{name}“ wurde in Millimetern mit Z nach oben gelesen, da STL-Dateien keine Einheit angeben.";
        model_too_large_to_sync: native_en "\"{name}\" is stored in this document, but it is too large to reach other people working on it.", native_de "„{name}“ ist in diesem Dokument gespeichert, aber zu groß, um andere Mitwirkende zu erreichen.", reuse_en "\"{name}\" is stored in this document, but it is too large to reach other people working on it.", reuse_de "„{name}“ ist in diesem Dokument gespeichert, aber zu groß, um andere Mitwirkende zu erreichen.";
        model_kept_in_browser: native_en "\"{name}\" is kept in this browser only. Other people, other devices and a downloaded document do not receive the model file.", native_de "„{name}“ liegt nur in diesem Browser. Andere Personen, andere Geräte und ein heruntergeladenes Dokument erhalten die Modelldatei nicht.", reuse_en "\"{name}\" is kept in this browser only. Other people, other devices and a downloaded document do not receive the model file.", reuse_de "„{name}“ liegt nur in diesem Browser. Andere Personen, andere Geräte und ein heruntergeladenes Dokument erhalten die Modelldatei nicht.";
        delete_asset: native_en "Delete asset", native_de "Objekt löschen", reuse_en "Delete asset", reuse_de "Objekt löschen";
        active_asset_section: native_en "Active asset", native_de "Aktives Objekt", reuse_en "Active asset", reuse_de "Aktives Objekt";
    }
}
//#endregion 🔖️Labels

//#region 🔖️Resolvers
/// 🗣️ Resolves the active label set from the shared OS-owned view context.
pub fn shooting_play_labels(view_state: &semio_plugin::ViewModel) -> &'static ShootingLabels {
    semio_plugin::resolve_labels::<ShootingLabels>(view_state)
}
//#endregion 🔖️Resolvers

//#region 🧪️Tests

//#endregion 🧪️Tests
