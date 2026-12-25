//! 🗃️ Symbol-table object decoders: table controls and table records.

use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::io::binary::snapshot::DwgBitReader;
use semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::fields::decode_complex_color_value;
use semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::fields::read_object_handle;
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::io::binary::snapshot::DwgText;
use semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::entities::DwgObjectLayout;

//#region 🔖️DwgStructuralCodec
//#region DwgRead
/// 🧩️ Decodes one table control object body from its main, string and handle streams.
pub fn decode_table_control_object(handle: u64, type_code: u16, data: &mut DwgBitReader<'_>, handle_reader: &mut DwgBitReader<'_>, object: &mut semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObject) -> Result<(), String> {
    use semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgBlockTableControl;
    use semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgDimensionStyleTableControl;
    use semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgLinetypeTableControl;
    use semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObjectBody;
    use semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgTableControlBody;
    use semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgTableControlEntries;
    use semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgTableControlEntry;
    let entry_count = match type_code {
        48 | 50 | 52 | 60 => data.read_bl().map(|value| value as usize),
        _ => data.read_bs().map(|value| value as usize),
    }
    .map_err(|error| format!("table control {handle:#x} entry count: {error}"))?;
    let additional_count = if type_code == 68 { data.read_rc().map_err(|error| format!("DIMSTYLE control {handle:#x} additional count: {error}"))? as usize } else { 0 };
    let mut entry_handles = Vec::with_capacity(entry_count.min(4096));
    for index in 0..entry_count {
        entry_handles.push(DwgTableControlEntry { handle: read_object_handle(handle_reader, handle).map_err(|error| format!("table control {handle:#x} entry {index}: {error}"))? });
    }
    let body = match type_code {
        48 => DwgTableControlBody::Block(DwgBlockTableControl {
            entry_handles,
            model_space_handle: Some(read_object_handle(handle_reader, handle)?.ok_or("BLOCK_CONTROL model-space handle is null")?),
            paper_space_handle: Some(read_object_handle(handle_reader, handle)?.ok_or("BLOCK_CONTROL paper-space handle is null")?),
        }),
        50 => DwgTableControlBody::Layer(DwgTableControlEntries { entry_handles }),
        52 => DwgTableControlBody::TextStyle(DwgTableControlEntries { entry_handles }),
        56 => DwgTableControlBody::Linetype(DwgLinetypeTableControl {
            entry_handles,
            by_block_handle: read_object_handle(handle_reader, handle)?.ok_or("LTYPE_CONTROL ByBlock handle is null")?,
            by_layer_handle: read_object_handle(handle_reader, handle)?.ok_or("LTYPE_CONTROL ByLayer handle is null")?,
        }),
        60 => DwgTableControlBody::View(DwgTableControlEntries { entry_handles }),
        62 => DwgTableControlBody::Ucs(DwgTableControlEntries { entry_handles }),
        64 => DwgTableControlBody::Viewport(DwgTableControlEntries { entry_handles }),
        66 => DwgTableControlBody::RegisteredApplication(DwgTableControlEntries { entry_handles }),
        68 => {
            let mut additional_handles = Vec::with_capacity(additional_count.min(4096));
            for index in 0..additional_count {
                additional_handles.push(
                    read_object_handle(handle_reader, handle)
                        .map_err(|error| format!("DIMSTYLE control {handle:#x} additional handle {index}: {error}"))?
                        .ok_or_else(|| format!("DIMSTYLE control {handle:#x} additional handle {index} is null"))?,
                );
            }
            DwgTableControlBody::DimensionStyle(DwgDimensionStyleTableControl { entry_handles, additional_handles })
        }
        _ => return Err(format!("unsupported table control type {type_code}")),
    };
    object.body = Some(DwgLogicalObjectBody::TableControl(body));

    Ok(())
}
/// 🎨️ A colour of a table record at its place in the record: a bare ACI index in AC1015 (negative on a
/// switched-off layer), a CMC colour with its optional book names from AC1018.
pub fn read_record_color(data: &mut DwgBitReader<'_>, text: &mut DwgText<'_>, layout: DwgObjectLayout) -> Result<semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgComplexColor, String> {
    if layout == DwgObjectLayout::R2000 {
        let value = match (data.read_bs()? as i16).unsigned_abs() {
            0 => semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgComplexColorValue::ByBlock,
            256 => semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgComplexColorValue::ByLayer,
            index => semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgComplexColorValue::ByAci { index },
        };
        return Ok(semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgComplexColor { index: 0, value, name: None, book_name: None });
    }
    let index = data.read_bs()?;
    let value = decode_complex_color_value(data.read_bl()?)?;
    let flags = data.read_rc()?;
    if flags > 3 {
        return Err(format!("CMC flags {flags:#x} are invalid"));
    }
    let name = if flags & 1 != 0 { Some(text.read(data)?) } else { None };
    let book_name = if flags & 2 != 0 { Some(text.read(data)?) } else { None };
    Ok(semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgComplexColor { index, value, name, book_name })
}
/// 🧩️ Decodes one table record object body, reading the fields of every version in specification
/// order. Returns what of an older record the model cannot hold.
pub fn decode_table_record_object(handle: u64, type_code: u16, layout: DwgObjectLayout, main_end_bit: usize, data: &mut DwgBitReader<'_>, handle_reader: &mut DwgBitReader<'_>, text: &mut DwgText<'_>, object: &mut semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObject) -> Result<Option<&'static str>, String> {
    let mut skipped = None;
    let name = text.read(data).map_err(|error| format!("table record {handle:#x} name: {error}"))?;
    let xref_resolution = if layout >= DwgObjectLayout::R2007 {
        data.read_bs().map_err(|error| format!("table record {handle:#x} xref resolution: {error}"))?
    } else {
        data.read_b()?;
        data.read_bs()?;
        if data.read_b()? { 256 } else { 0 }
    };
    if !matches!(xref_resolution, 0 | 256) {
        return Err(format!("table record {handle:#x} xref resolution {xref_resolution} is invalid"));
    }
    let xref_handle = read_object_handle(handle_reader, handle).map_err(|error| format!("table record {handle:#x} xref handle: {error}"))?;
    let common = semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgTableRecordCommon { name, xref_resolution, xref_handle };
    let body = match type_code {
        49 => semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgTableRecordBody::BlockHeader(read_block_header(handle, layout, common, data, handle_reader, text, &mut skipped)?),
        51 => semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgTableRecordBody::Layer(read_layer(handle, layout, common, data, handle_reader, text)?),
        53 => {
            let is_shape = data.read_b()?;
            let is_vertical = data.read_b()?;
            let text_size = data.read_bd()?;
            let width_factor = data.read_bd()?;
            let oblique_angle = data.read_bd()?;
            let generation = data.read_rc()?;
            let last_height = data.read_bd()?;
            let font_file = text.read(data)?;
            let big_font_file = text.read(data)?;
            semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgTableRecordBody::TextStyle(semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgTextStyleTableRecord { common, is_shape, is_vertical, text_size, width_factor, oblique_angle, generation, last_height, font_file, big_font_file })
        }
        57 => semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgTableRecordBody::Linetype(read_linetype(handle, layout, common, data, handle_reader, text)?),
        65 => semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgTableRecordBody::Viewport(read_viewport_record(handle, layout, common, data, handle_reader, text)?),
        67 => semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgTableRecordBody::RegisteredApplication(semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgRegisteredApplicationTableRecord { common, group_71: data.read_rc()? }),
        69 => semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgTableRecordBody::DimensionStyle(read_dimension_style(handle, layout, common, data, handle_reader, text)?),
        other => return Err(format!("unsupported table record type {other}")),
    };
    if data.bit_position() != main_end_bit {
        return Err(format!("table record {handle:#x} main stream is not exactly consumed: {} != {main_end_bit}", data.bit_position()));
    }
    object.body = Some(semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObjectBody::TableRecord(body));
    Ok(skipped)
}
fn read_block_header(handle: u64, layout: DwgObjectLayout, common: semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgTableRecordCommon, data: &mut DwgBitReader<'_>, handles: &mut DwgBitReader<'_>, text: &mut DwgText<'_>, skipped: &mut Option<&'static str>) -> Result<semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgBlockHeaderTableRecord, String> {
    let required = |handles: &mut DwgBitReader<'_>, what: &str| -> Result<u64, String> { read_object_handle(handles, handle)?.ok_or_else(|| format!("block header {handle:#x} {what} is null")) };
    let anonymous = data.read_b()?;
    let has_attributes = data.read_b()?;
    let is_xref = data.read_b()?;
    let xref_overlaid = data.read_b()?;
    let xref_loaded = data.read_b()?;
    let internal = !is_xref && !xref_overlaid;
    let owned_count = if internal && layout >= DwgObjectLayout::R2004 { data.read_bl()? as usize } else { 0 };
    let base_point = data.read_3bd()?;
    let xref_path = text.read(data)?;
    let mut insert_count = 0usize;
    loop {
        let marker = data.read_rc()?;
        if marker == 0 {
            break;
        }
        if marker != 1 || insert_count >= 0xefffff {
            return Err(format!("block header {handle:#x} insert marker {marker} is invalid"));
        }
        insert_count += 1;
    }
    let description = text.read(data)?;
    let preview_size = data.read_bl()? as usize;
    if preview_size != 0 {
        if layout >= DwgObjectLayout::R2010 {
            return Err(format!("block header {handle:#x} has unsupported semantic preview of {preview_size} bytes"));
        }
        data.skip_bits(preview_size.checked_mul(8).ok_or("block preview size overflow")?)?;
        *skipped = Some("block preview picture");
    }
    let (insert_units, explodable, block_scaling) = if layout >= DwgObjectLayout::R2007 { (data.read_bs()?, data.read_b()?, data.read_rc()?) } else { (0, true, 0) };
    let block_entity_handle = required(handles, "block entity")?;
    if internal && layout == DwgObjectLayout::R2000 {
        read_object_handle(handles, handle)?;
        read_object_handle(handles, handle)?;
    }
    let mut owned_entity_handles = Vec::with_capacity(owned_count.min(4096));
    for _ in 0..owned_count {
        owned_entity_handles.push(required(handles, "owned entity")?);
    }
    let end_block_entity_handle = required(handles, "end-block entity")?;
    let mut insert_backreference_handles = Vec::with_capacity(insert_count.min(4096));
    for _ in 0..insert_count {
        insert_backreference_handles.push(required(handles, "insert backreference")?);
    }
    let layout_handle = read_object_handle(handles, handle)?;
    Ok(semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgBlockHeaderTableRecord { common, anonymous, has_attributes, is_xref, xref_overlaid, xref_loaded, owned_entity_handles, base_point, xref_path, insert_backreference_handles, description, insert_units, explodable, block_scaling, block_entity_handle, end_block_entity_handle, layout_handle })
}
fn read_layer(base: u64, layout: DwgObjectLayout, common: semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgTableRecordCommon, data: &mut DwgBitReader<'_>, handles: &mut DwgBitReader<'_>, text: &mut DwgText<'_>) -> Result<semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgLayerTableRecord, String> {
    let flags = data.read_bs()?;
    let color = read_record_color(data, text, layout)?;
    let plot_style_handle = read_object_handle(handles, base)?;
    let material_handle = if layout >= DwgObjectLayout::R2007 { read_object_handle(handles, base)? } else { None };
    let linetype_handle = read_object_handle(handles, base)?;
    Ok(semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgLayerTableRecord {
        common,
        frozen: flags & 1 != 0,
        off: flags & 2 != 0,
        frozen_in_new_viewports: flags & 4 != 0,
        locked: flags & 8 != 0,
        plottable: flags & 16 != 0,
        lineweight: ((flags & 0x03e0) >> 5) as u8,
        color,
        plot_style_handle,
        material_handle,
        linetype_handle,
    })
}
fn read_linetype(handle: u64, layout: DwgObjectLayout, common: semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgTableRecordCommon, data: &mut DwgBitReader<'_>, handles: &mut DwgBitReader<'_>, text: &mut DwgText<'_>) -> Result<semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgLinetypeTableRecord, String> {
    let description = text.read(data)?;
    let pattern_length = data.read_bd()?;
    let alignment = data.read_rc()?;
    let dash_count = usize::from(data.read_rc()?);
    let mut dashes = Vec::with_capacity(dash_count);
    for _ in 0..dash_count {
        dashes.push(semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgLinetypeDash {
            length: data.read_bd()?,
            complex_shape_code: data.read_bs()?,
            x_offset: data.read_rd()?,
            y_offset: data.read_rd()?,
            scale: data.read_bd()?,
            rotation: data.read_bd()?,
            shape_flags: data.read_bs()?,
            style_handle: None,
            text: None,
        });
    }
    if layout < DwgObjectLayout::R2007 {
        if dashes.iter().any(|dash| dash.shape_flags & 4 != 0) {
            return Err(format!("linetype {handle:#x} text dashes are not modelled"));
        }
        data.skip_bits(256 * 8)?;
    }
    for dash in &mut dashes {
        dash.style_handle = read_object_handle(handles, handle)?;
    }
    Ok(semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgLinetypeTableRecord { common, description, pattern_length, alignment, dashes })
}
fn read_viewport_record(handle: u64, layout: DwgObjectLayout, common: semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgTableRecordCommon, data: &mut DwgBitReader<'_>, handles: &mut DwgBitReader<'_>, text: &mut DwgText<'_>) -> Result<semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgViewportTableRecord, String> {
    let lit = layout >= DwgObjectLayout::R2007;
    let mut value = semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgViewportTableRecord {
        common,
        view_height: data.read_bd()?,
        view_width: data.read_bd()?,
        center: data.read_2rd()?,
        target: data.read_3bd()?,
        direction: data.read_3bd()?,
        twist: data.read_bd()?,
        lens_length: data.read_bd()?,
        front_clipping: data.read_bd()?,
        back_clipping: data.read_bd()?,
        view_mode: [data.read_b()?, data.read_b()?, data.read_b()?, data.read_b()?],
        render_mode: data.read_rc()?,
        use_default_lights: true,
        default_lighting_type: 1,
        ..Default::default()
    };
    if lit {
        value.use_default_lights = data.read_b()?;
        value.default_lighting_type = data.read_rc()?;
        value.brightness = data.read_bd()?;
        value.contrast = data.read_bd()?;
        value.ambient_color = read_record_color(data, text, layout)?;
    } else {
        value.ambient_color = semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgComplexColor { index: 0, value: semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgComplexColorValue::ByAci { index: 250 }, name: None, book_name: None };
    }
    value.lower_left = data.read_2rd()?;
    value.upper_right = data.read_2rd()?;
    value.ucs_follow = data.read_b()?;
    value.circle_zoom = data.read_bs()?;
    value.fast_zoom = data.read_b()?;
    value.ucs_icon = data.read_bb()?;
    value.grid_mode = data.read_b()?;
    value.grid_unit = data.read_2rd()?;
    value.snap_mode = data.read_b()?;
    value.snap_style = data.read_b()?;
    value.snap_isopair = data.read_bs()?;
    value.snap_angle = data.read_bd()?;
    value.snap_base = data.read_2rd()?;
    value.snap_unit = data.read_2rd()?;
    value.ucs_at_origin = data.read_b()?;
    value.ucs_viewport = data.read_b()?;
    value.ucs_origin = data.read_3bd()?;
    value.ucs_x_axis = data.read_3bd()?;
    value.ucs_y_axis = data.read_3bd()?;
    value.ucs_elevation = data.read_bd()?;
    value.ucs_orthographic_view = data.read_bs()?;
    if lit {
        value.grid_flags = data.read_bs()?;
        value.grid_major = data.read_bs()?;
    } else {
        value.grid_flags = 3;
        value.grid_major = 5;
    }
    if lit {
        value.background_handle = read_object_handle(handles, handle)?;
        value.visual_style_handle = read_object_handle(handles, handle)?;
        value.sun_handle = read_object_handle(handles, handle)?;
    }
    value.named_ucs_handle = read_object_handle(handles, handle)?;
    value.base_ucs_handle = read_object_handle(handles, handle)?;
    Ok(value)
}
fn read_dimension_style(handle: u64, layout: DwgObjectLayout, common: semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgTableRecordCommon, data: &mut DwgBitReader<'_>, handles: &mut DwgBitReader<'_>, text: &mut DwgText<'_>) -> Result<semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgDimensionStyleTableRecord, String> {
    let extended = layout >= DwgObjectLayout::R2007;
    let dimension_postfix = text.read(data)?;
    let alternate_postfix = text.read(data)?;
    let mut geometry = semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgDimensionGeometry {
        scale: data.read_bd()?,
        arrow_size: data.read_bd()?,
        extension_origin_offset: data.read_bd()?,
        dimension_line_increment: data.read_bd()?,
        extension_line_extension: data.read_bd()?,
        rounding: data.read_bd()?,
        dimension_line_extension: data.read_bd()?,
        plus_tolerance: data.read_bd()?,
        minus_tolerance: data.read_bd()?,
        fixed_extension_length: 1.0,
        jog_angle: std::f64::consts::FRAC_PI_4,
    };
    let mut fill_mode = 0;
    let mut fill_color = semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgComplexColor { index: 0, value: semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgComplexColorValue::ByBlock, name: None, book_name: None };
    if extended {
        geometry.fixed_extension_length = data.read_bd()?;
        geometry.jog_angle = data.read_bd()?;
        fill_mode = data.read_bs()?;
        fill_color = read_record_color(data, text, layout)?;
    }
    let behavior = semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgDimensionBehavior {
        tolerance: data.read_b()?,
        limits: data.read_b()?,
        text_inside_horizontal: data.read_b()?,
        text_outside_horizontal: data.read_b()?,
        suppress_extension_1: data.read_b()?,
        suppress_extension_2: data.read_b()?,
        text_vertical_alignment: data.read_bs()?,
        zero_suppression: data.read_bs()?,
        angular_zero_suppression: data.read_bs()?,
        arc_symbol: if extended { data.read_bs()? } else { 0 },
    };
    let mut dimension_text = semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgDimensionText {
        height: data.read_bd()?,
        center_mark_size: data.read_bd()?,
        tick_size: data.read_bd()?,
        alternate_scale: data.read_bd()?,
        linear_scale: data.read_bd()?,
        vertical_position: data.read_bd()?,
        tolerance_scale: data.read_bd()?,
        gap: data.read_bd()?,
        alternate_rounding: data.read_bd()?,
        alternate_enabled: data.read_b()?,
        alternate_decimals: data.read_bs()?,
        text_outside_extensions: data.read_b()?,
        separate_arrowheads: data.read_b()?,
        force_text_inside: data.read_b()?,
        suppress_outside_extensions: data.read_b()?,
        ..Default::default()
    };
    dimension_text.dimension_line_color = read_record_color(data, text, layout)?;
    dimension_text.extension_line_color = read_record_color(data, text, layout)?;
    dimension_text.text_color = read_record_color(data, text, layout)?;
    let units = semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgDimensionUnits {
        alternate_decimal_places: data.read_bs()?,
        decimal_places: data.read_bs()?,
        tolerance_decimal_places: data.read_bs()?,
        alternate_units: data.read_bs()?,
        alternate_tolerance_decimal_places: data.read_bs()?,
        angular_units: data.read_bs()?,
        fraction_format: data.read_bs()?,
        linear_units: data.read_bs()?,
        decimal_separator: data.read_bs()?,
        text_movement: data.read_bs()?,
        text_horizontal_alignment: data.read_bs()?,
        suppress_dimension_line_1: data.read_b()?,
        suppress_dimension_line_2: data.read_b()?,
        tolerance_vertical_alignment: data.read_bs()?,
        tolerance_zero_suppression: data.read_bs()?,
        alternate_zero_suppression: data.read_bs()?,
        alternate_tolerance_zero_suppression: data.read_bs()?,
        user_positioned_text: data.read_b()?,
        arrow_text_fit: data.read_bs()?,
    };
    let mut r2010 = semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgDimensionR2010 { alternate_measurement_factor: 100.0, measurement_factor: 100.0, ..Default::default() };
    if extended {
        r2010.fixed_extension_enabled = data.read_b()?;
    }
    if layout >= DwgObjectLayout::R2010 {
        r2010.text_direction = data.read_b()?;
        r2010.alternate_measurement_factor = data.read_bd()?;
        r2010.alternate_measurement_suffix = text.read(data)?;
        r2010.measurement_factor = data.read_bd()?;
        r2010.measurement_suffix = text.read(data)?;
    }
    r2010.dimension_lineweight = data.read_bs()?;
    r2010.extension_lineweight = data.read_bs()?;
    r2010.flag = data.read_b()?;
    let mut value = semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgDimensionStyleTableRecord {
        common,
        dimension_postfix,
        alternate_postfix,
        geometry,
        fill_mode,
        fill_color,
        behavior,
        text: dimension_text,
        units,
        r2010,
        text_style_handle: read_object_handle(handles, handle)?,
        leader_arrow_handle: read_object_handle(handles, handle)?,
        arrow_handle: read_object_handle(handles, handle)?,
        arrow_1_handle: read_object_handle(handles, handle)?,
        arrow_2_handle: read_object_handle(handles, handle)?,
        dimension_linetype_handle: None,
        extension_1_linetype_handle: None,
        extension_2_linetype_handle: None,
    };
    if extended {
        value.dimension_linetype_handle = read_object_handle(handles, handle)?;
        value.extension_1_linetype_handle = read_object_handle(handles, handle)?;
        value.extension_2_linetype_handle = read_object_handle(handles, handle)?;
    }
    Ok(value)
}
//#endregion DwgRead
//#endregion 🔖️DwgStructuralCodec
