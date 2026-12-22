//! 🗣️ Raster app — locale/terminology (constitutional: general). One `app_labels!` block, never split
//! (TEMPLATE.md §4).

//#region 🔖️Terminology
semio_ui_locale::app_labels! {
    /// 🗣️ Complete UI label set for the raster app; one field per label makes every locale combination
    /// compile-checked.
    pub struct RasterPlayLabels {
        filter: native_en "Filter", native_de "Filter", reuse_en "Filter", reuse_de "Filter";
        filter_amount: native_en "Filter amount", native_de "Filterstärke", reuse_en "Filter amount", reuse_de "Filterstärke";
        apply_filter: native_en "Apply Filter", native_de "Filter anwenden", reuse_en "Apply Filter", reuse_de "Filter anwenden";
        pixel_width: native_en "Pixel width", native_de "Pixelbreite", reuse_en "Pixel width", reuse_de "Pixelbreite";
        pixel_height: native_en "Pixel height", native_de "Pixelhöhe", reuse_en "Pixel height", reuse_de "Pixelhöhe";
        crop_x: native_en "Crop X", native_de "Zuschnitt X", reuse_en "Crop X", reuse_de "Zuschnitt X";
        crop_y: native_en "Crop Y", native_de "Zuschnitt Y", reuse_en "Crop Y", reuse_de "Zuschnitt Y";
        bilinear: native_en "Bilinear sampling", native_de "Bilineare Abtastung", reuse_en "Bilinear sampling", reuse_de "Bilineare Abtastung";
        resize_pixels: native_en "Resize Pixels", native_de "Pixelgröße ändern", reuse_en "Resize Pixels", reuse_de "Pixelgröße ändern";
        crop_pixels: native_en "Crop Pixels", native_de "Pixel zuschneiden", reuse_en "Crop Pixels", reuse_de "Pixel zuschneiden";
        crop_to_selection: native_en "Crop to Selection", native_de "Auf Auswahl zuschneiden", reuse_en "Crop to Selection", reuse_de "Auf Auswahl zuschneiden";
        invert_pixels: native_en "Invert Pixels", native_de "Pixel invertieren", reuse_en "Invert Pixels", reuse_de "Pixel invertieren";
        grayscale: native_en "Grayscale", native_de "Graustufen", reuse_en "Grayscale", reuse_de "Graustufen";
        clear_pixels: native_en "Clear Pixels", native_de "Pixel leeren", reuse_en "Clear Pixels", reuse_de "Pixel leeren";
        flip_horizontal: native_en "Flip Horizontally", native_de "Horizontal spiegeln", reuse_en "Flip Horizontally", reuse_de "Horizontal spiegeln";
        flip_vertical: native_en "Flip Vertically", native_de "Vertikal spiegeln", reuse_en "Flip Vertically", reuse_de "Vertikal spiegeln";
        saturation: native_en "Saturation", native_de "Sättigung", reuse_en "Saturation", reuse_de "Sättigung";
        gamma: native_en "Gamma", native_de "Gamma", reuse_en "Gamma", reuse_de "Gamma";
        threshold: native_en "Threshold", native_de "Schwellenwert", reuse_en "Threshold", reuse_de "Schwellenwert";
        posterize: native_en "Posterize", native_de "Tontrennung", reuse_en "Posterize", reuse_de "Tontrennung";
        blur: native_en "Blur", native_de "Weichzeichnen", reuse_en "Blur", reuse_de "Weichzeichnen";
        sharpen: native_en "Sharpen", native_de "Schärfen", reuse_en "Sharpen", reuse_de "Schärfen";
        fill_selection: native_en "Fill Selection", native_de "Auswahl füllen", reuse_en "Fill Selection", reuse_de "Auswahl füllen";
        select_all: native_en "Select All", native_de "Alles auswählen", reuse_en "Select All", reuse_de "Alles auswählen";
        select_none: native_en "Deselect", native_de "Auswahl aufheben", reuse_en "Deselect", reuse_de "Auswahl aufheben";
        select_invert: native_en "Invert Selection", native_de "Auswahl umkehren", reuse_en "Invert Selection", reuse_de "Auswahl umkehren";
        selection_grow: native_en "Grow Selection", native_de "Auswahl erweitern", reuse_en "Grow Selection", reuse_de "Auswahl erweitern";
        selection_shrink: native_en "Shrink Selection", native_de "Auswahl verkleinern", reuse_en "Shrink Selection", reuse_de "Auswahl verkleinern";
        selection_feather: native_en "Feather Selection", native_de "Weiche Auswahlkante", reuse_en "Feather Selection", reuse_de "Weiche Auswahlkante";
        selection_color_range: native_en "Select Color Range", native_de "Farbbereich auswählen", reuse_en "Select Color Range", reuse_de "Farbbereich auswählen";
        selection_radius: native_en "Selection radius", native_de "Auswahlradius", reuse_en "Selection radius", reuse_de "Auswahlradius";
        mask_from_selection: native_en "Mask From Selection", native_de "Maske aus Auswahl", reuse_en "Mask From Selection", reuse_de "Maske aus Auswahl";
        rotate_clockwise: native_en "Rotate 90° Clockwise", native_de "90° im Uhrzeigersinn drehen", reuse_en "Rotate 90° Clockwise", reuse_de "90° im Uhrzeigersinn drehen";
        rotate_counterclockwise: native_en "Rotate 90° Counterclockwise", native_de "90° gegen den Uhrzeigersinn drehen", reuse_en "Rotate 90° Counterclockwise", reuse_de "90° gegen den Uhrzeigersinn drehen";
        brightness: native_en "Brightness", native_de "Helligkeit", reuse_en "Brightness", reuse_de "Helligkeit";
        contrast: native_en "Contrast", native_de "Kontrast", reuse_en "Contrast", reuse_de "Kontrast";
        mask_present: native_en "Layer mask", native_de "Ebenenmaske", reuse_en "Layer mask", reuse_de "Ebenenmaske";
        mask_enabled: native_en "Enable mask", native_de "Maske aktivieren", reuse_en "Enable mask", reuse_de "Maske aktivieren";
        scale_x: native_en "Horizontal scale", native_de "Horizontale Skalierung", reuse_en "Horizontal scale", reuse_de "Horizontale Skalierung";
        scale_y: native_en "Vertical scale", native_de "Vertikale Skalierung", reuse_en "Vertical scale", reuse_de "Vertikale Skalierung";
        rotation: native_en "Rotation", native_de "Drehung", reuse_en "Rotation", reuse_de "Drehung";
        shear_x: native_en "Horizontal shear", native_de "Horizontale Scherung", reuse_en "Horizontal shear", reuse_de "Horizontale Scherung";
        mask_linked: native_en "Link mask to layer", native_de "Maske mit Ebene verknüpfen", reuse_en "Link mask to layer", reuse_de "Maske mit Ebene verknüpfen";
        mask_shear_x: native_en "Mask horizontal shear", native_de "Horizontale Maskenscherung", reuse_en "Mask horizontal shear", reuse_de "Horizontale Maskenscherung";
        mask_invert: native_en "Invert mask", native_de "Maske umkehren", reuse_en "Invert mask", reuse_de "Maske umkehren";
        mask_x: native_en "Mask X position", native_de "Maskenposition X", reuse_en "Mask X position", reuse_de "Maskenposition X";
        mask_y: native_en "Mask Y position", native_de "Maskenposition Y", reuse_en "Mask Y position", reuse_de "Maskenposition Y";
        mask_scale_x: native_en "Mask horizontal scale", native_de "Horizontale Maskenskalierung", reuse_en "Mask horizontal scale", reuse_de "Horizontale Maskenskalierung";
        mask_scale_y: native_en "Mask vertical scale", native_de "Vertikale Maskenskalierung", reuse_en "Mask vertical scale", reuse_de "Vertikale Maskenskalierung";
        mask_rotation: native_en "Mask rotation (°)", native_de "Maskendrehung (°)", reuse_en "Mask rotation (°)", reuse_de "Maskendrehung (°)";
        mask_width: native_en "Mask display width", native_de "Maskenanzeigebreite", reuse_en "Mask display width", reuse_de "Maskenanzeigebreite";
        mask_height: native_en "Mask display height", native_de "Maskenanzeigehöhe", reuse_en "Mask display height", reuse_de "Maskenanzeigehöhe";
        masks: native_en "Masks", native_de "Masken", reuse_en "Masks", reuse_de "Masken";
        no_masks: native_en "No masks", native_de "Keine Masken", reuse_en "No masks", reuse_de "Keine Masken";
        mask_suffix: native_en "mask", native_de "Maske", reuse_en "mask", reuse_de "Maske";
        merge_down_hint: native_en "Combine this layer with the layer below. Both must be visible pixels or groups using Normal blend, with no locks in either subtree or their parents.", native_de "Diese Ebene mit der darunterliegenden vereinen. Beide müssen sichtbare Pixel- oder Gruppenebenen im normalen Mischmodus sein, ohne Sperren in ihren Unterbäumen oder Elternebenen.", reuse_en "Combine this layer with the layer below. Both must be visible pixels or groups using Normal blend, with no locks in either subtree or their parents.", reuse_de "Diese Ebene mit der darunterliegenden vereinen. Beide müssen sichtbare Pixel- oder Gruppenebenen im normalen Mischmodus sein, ohne Sperren in ihren Unterbäumen oder Elternebenen.";
        duplicate_layer: native_en "Duplicate Layer", native_de "Ebene duplizieren", reuse_en "Duplicate Layer", reuse_de "Ebene duplizieren";
        delete_layer: native_en "Delete Layer", native_de "Ebene löschen", reuse_en "Delete Layer", reuse_de "Ebene löschen";
        merge_down: native_en "Merge Down", native_de "Nach unten vereinen", reuse_en "Merge Down", reuse_de "Nach unten vereinen";
        layer_kinds: native_en "Layer kinds", native_de "Ebenenarten", reuse_en "Layer kinds", reuse_de "Ebenenarten";
        layer: native_en "Layer", native_de "Ebene", reuse_en "Layer", reuse_de "Ebene";
        pixel_layer: native_en "Pixel layer", native_de "Pixelebene", reuse_en "Pixel layer", reuse_de "Pixelebene";
        group_layer: native_en "Group", native_de "Gruppe", reuse_en "Group", reuse_de "Gruppe";
        adjustment_layer: native_en "Adjustment", native_de "Anpassung", reuse_en "Adjustment", reuse_de "Anpassung";
        catalogue_pixel: native_en "pixel — paintable bitmap layer", native_de "pixel — bearbeitbare Bitmap-Ebene", reuse_en "pixel — paintable bitmap layer", reuse_de "pixel — bearbeitbare Bitmap-Ebene";
        catalogue_group: native_en "group — nested layer stack", native_de "group — verschachtelter Ebenenstapel", reuse_en "group — nested layer stack", reuse_de "group — verschachtelter Ebenenstapel";
        catalogue_adjustment: native_en "adjustment — non-destructive filter", native_de "adjustment — zerstörungsfreier Filter", reuse_en "adjustment — non-destructive filter", reuse_de "adjustment — zerstörungsfreier Filter";
        window_composite: native_en "Composite", native_de "Komposit", reuse_en "Composite", reuse_de "Komposit";
        window_navigator: native_en "Navigator", native_de "Navigator", reuse_en "Navigator", reuse_de "Navigator";
        name: native_en "Name", native_de "Name", reuse_en "Name", reuse_de "Name";
        opacity: native_en "Opacity", native_de "Deckkraft", reuse_en "Opacity", reuse_de "Deckkraft";
        mixed: native_en "Mixed", native_de "Gemischt", reuse_en "Mixed", reuse_de "Gemischt";
        schema_prefix: native_en "Schema", native_de "Schema", reuse_en "Schema", reuse_de "Schema";
        brush_prefix: native_en "Brush", native_de "Pinsel", reuse_en "Brush", reuse_de "Pinsel";
        eraser: native_en "Eraser", native_de "Radiergummi", reuse_en "Eraser", reuse_de "Radiergummi";
        brush_size: native_en "Size", native_de "Größe", reuse_en "Size", reuse_de "Größe";
        zoom: native_en "Zoom", native_de "Zoom", reuse_en "Zoom", reuse_de "Zoom";
        selection_merge: native_en "Selection mode", native_de "Auswahlmodus", reuse_en "Selection mode", reuse_de "Auswahlmodus";
        selection_replace: native_en "Replace", native_de "Ersetzen", reuse_en "Replace", reuse_de "Ersetzen";
        selection_add: native_en "Add", native_de "Hinzufügen", reuse_en "Add", reuse_de "Hinzufügen";
        selection_subtract: native_en "Subtract", native_de "Abziehen", reuse_en "Subtract", reuse_de "Abziehen";
        selection_intersect: native_en "Intersect", native_de "Schnittmenge", reuse_en "Intersect", reuse_de "Schnittmenge";
        paint_target: native_en "Edit target", native_de "Bearbeitungsziel", reuse_en "Edit target", reuse_de "Bearbeitungsziel";
        paint_pixels: native_en "Pixels", native_de "Pixel", reuse_en "Pixels", reuse_de "Pixel";
        paint_mask: native_en "Mask", native_de "Maske", reuse_en "Mask", reuse_de "Maske";
        mask_value: native_en "Mask value", native_de "Maskenwert", reuse_en "Mask value", reuse_de "Maskenwert";
        bucket: native_en "Bucket", native_de "Farbeimer", reuse_en "Bucket", reuse_de "Farbeimer";
        fill_tolerance: native_en "Tolerance", native_de "Toleranz", reuse_en "Tolerance", reuse_de "Toleranz";
        brush_hardness: native_en "Hardness", native_de "Härte", reuse_en "Hardness", reuse_de "Härte";
        foreground: native_en "Foreground", native_de "Vordergrund", reuse_en "Foreground", reuse_de "Vordergrund";
        inspection: native_en "Inspection", native_de "Inspektion", reuse_en "Inspection", reuse_de "Inspektion";
        locked: native_en "Locked", native_de "Gesperrt", reuse_en "Locked", reuse_de "Gesperrt";
        locked_hint: native_en "Unlock the layer or its protected parent or children to edit it.", native_de "Entsperre die Ebene oder ihre geschützten Eltern- oder Unterebenen, um sie zu bearbeiten.", reuse_en "Unlock the layer or its protected parent or children to edit it.", reuse_de "Entsperre die Ebene oder ihre geschützten Eltern- oder Unterebenen, um sie zu bearbeiten.";
        visible: native_en "Visible", native_de "Sichtbar", reuse_en "Visible", reuse_de "Sichtbar";
        blend_mode: native_en "Blend mode", native_de "Mischmodus", reuse_en "Blend mode", reuse_de "Mischmodus";
        position_x: native_en "X position", native_de "X-Position", reuse_en "X position", reuse_de "X-Position";
        position_y: native_en "Y position", native_de "Y-Position", reuse_en "Y position", reuse_de "Y-Position";
        width: native_en "Display width", native_de "Anzeigebreite", reuse_en "Display width", reuse_de "Anzeigebreite";
        height: native_en "Display height", native_de "Anzeigehöhe", reuse_en "Display height", reuse_de "Anzeigehöhe";
        blend_normal: native_en "Normal", native_de "Normal", reuse_en "Normal", reuse_de "Normal";
        blend_multiply: native_en "Multiply", native_de "Multiplizieren", reuse_en "Multiply", reuse_de "Multiplizieren";
        blend_screen: native_en "Screen", native_de "Negativ multiplizieren", reuse_en "Screen", reuse_de "Negativ multiplizieren";
        blend_darken: native_en "Darken", native_de "Abdunkeln", reuse_en "Darken", reuse_de "Abdunkeln";
        blend_lighten: native_en "Lighten", native_de "Aufhellen", reuse_en "Lighten", reuse_de "Aufhellen";
        blend_difference: native_en "Difference", native_de "Differenz", reuse_en "Difference", reuse_de "Differenz";
        blend_overlay: native_en "Overlay", native_de "Ineinanderkopieren", reuse_en "Overlay", reuse_de "Ineinanderkopieren";
        blend_color_dodge: native_en "Color dodge", native_de "Farbig abwedeln", reuse_en "Color dodge", reuse_de "Farbig abwedeln";
        blend_color_burn: native_en "Color burn", native_de "Farbig nachbelichten", reuse_en "Color burn", reuse_de "Farbig nachbelichten";
        blend_hard_light: native_en "Hard light", native_de "Hartes Licht", reuse_en "Hard light", reuse_de "Hartes Licht";
        blend_soft_light: native_en "Soft light", native_de "Weiches Licht", reuse_en "Soft light", reuse_de "Weiches Licht";
        blend_exclusion: native_en "Exclusion", native_de "Ausschluss", reuse_en "Exclusion", reuse_de "Ausschluss";
        blend_hue: native_en "Hue", native_de "Farbton", reuse_en "Hue", reuse_de "Farbton";
        blend_saturation: native_en "Saturation", native_de "Sättigung", reuse_en "Saturation", reuse_de "Sättigung";
        blend_color: native_en "Color", native_de "Farbe", reuse_en "Color", reuse_de "Farbe";
        blend_luminosity: native_en "Luminosity", native_de "Luminanz", reuse_en "Luminosity", reuse_de "Luminanz";


    }
}

/// 🗣️ Resolves the raster app's label set for a config's locale — the one call site every window/panel
/// render fn goes through.
pub fn raster_play_labels(view_state: &semio_plugin::ViewModel) -> &'static RasterPlayLabels {
    semio_plugin::resolve_labels::<RasterPlayLabels>(view_state)
}
//#endregion 🔖️Terminology
