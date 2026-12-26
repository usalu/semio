//! 🧹️ Keeps a partly loaded drawing free of handles to records that were not loaded: optional
//! references are nulled or removed, required styles and layers move to a remaining one, and objects
//! that cannot exist without a lost record are dropped with their own notice. References inside
//! preserved bit streams and inside dynamic-block and associativity graphs stay as the file has them.

use semio_s_artifact_stdio_dwg_snapshot_objects::{DwgLogicalObject, DwgLogicalObjectBody, DwgNotice};
use semio_s_artifact_stdio_dwg_snapshot_objects_entities::{DwgEntityBody, DwgEntityColorKind, DwgEntityCommon, DwgEntityReferenceMode, DwgOpaqueReason};
use semio_s_artifact_stdio_dwg_snapshot_objects_tables::{DwgTableControlBody, DwgTableRecordBody};
use std::collections::BTreeSet;

/// 🕳️ The handles that notices name and no loaded object carries.
pub fn dropped_handles(objects: &[DwgLogicalObject], lost: &[DwgNotice]) -> BTreeSet<u64> {
    let loaded: BTreeSet<u64> = objects.iter().map(|object| object.handle).collect();
    lost.iter().map(|notice| notice.handle).filter(|handle| *handle != 0 && !loaded.contains(handle)).collect()
}

fn needs_dropped(object: &DwgLogicalObject, dropped: &BTreeSet<u64>) -> bool {
    let gone = |handle: u64| dropped.contains(&handle);
    let unterminated = |attributes: &[u64], end: Option<u64>| end.map_or(!attributes.is_empty(), gone);
    let sub_entity = matches!(object.type_code, 2 | 6 | 10..=14) && object.owner_handle.is_some_and(gone);
    match object.body.as_ref() {
        Some(DwgLogicalObjectBody::Entity(body)) => {
            sub_entity
                || match body {
                    DwgEntityBody::Insert(value) => gone(value.block_header_handle) || unterminated(&value.attribute_handles, value.sequence_end_handle),
                    DwgEntityBody::MInsert(value) => gone(value.insert.block_header_handle) || unterminated(&value.insert.attribute_handles, value.insert.sequence_end_handle),
                    DwgEntityBody::Polyline2d(value) => value.sequence_end_handle == 0 || gone(value.sequence_end_handle),
                    DwgEntityBody::Polyline3d(value) => value.sequence_end_handle == 0 || gone(value.sequence_end_handle),
                    DwgEntityBody::PolyfaceMesh(value) => value.sequence_end_handle == 0 || gone(value.sequence_end_handle),
                    _ => false,
                }
        }
        Some(DwgLogicalObjectBody::Layout(value)) => gone(value.block_header_handle),
        Some(DwgLogicalObjectBody::SortEntitiesTable(value)) => gone(value.block_header_handle),
        _ => false,
    }
}

struct Fallbacks {
    layer: Option<u64>,
    text_style: Option<u64>,
    dimension_style: Option<u64>,
}

impl Fallbacks {
    fn of(objects: &[DwgLogicalObject]) -> Self {
        let mut found = Self { layer: None, text_style: None, dimension_style: None };
        for object in objects {
            match object.body.as_ref() {
                Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::Layer(layer))) if layer.common.name == "0" || found.layer.is_none() => found.layer = Some(object.handle),
                Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::TextStyle(_))) => found.text_style = found.text_style.or(Some(object.handle)),
                Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::DimensionStyle(_))) => found.dimension_style = found.dimension_style.or(Some(object.handle)),
                _ => {}
            }
        }
        found
    }
}

fn clear(reference: &mut Option<u64>, dropped: &BTreeSet<u64>) {
    if reference.is_some_and(|handle| dropped.contains(&handle)) {
        *reference = None;
    }
}

fn replace(reference: &mut u64, dropped: &BTreeSet<u64>, fallback: Option<u64>) {
    if dropped.contains(reference) {
        *reference = fallback.unwrap_or_default();
    }
}

fn retain(references: &mut Vec<u64>, dropped: &BTreeSet<u64>) {
    references.retain(|handle| !dropped.contains(handle));
}

fn prune_common(common: &mut DwgEntityCommon, dropped: &BTreeSet<u64>, fallbacks: &Fallbacks) {
    let gone = |handle: u64| dropped.contains(&handle);
    replace(&mut common.layer_handle, dropped, fallbacks.layer);
    if common.linetype_handle.is_some_and(gone) {
        (common.linetype, common.linetype_handle) = (DwgEntityReferenceMode::ByLayer, None);
    }
    if common.material_handle.is_some_and(gone) {
        (common.material, common.material_handle) = (DwgEntityReferenceMode::ByLayer, None);
    }
    if common.plot_style_handle.is_some_and(gone) {
        (common.plot_style, common.plot_style_handle) = (DwgEntityReferenceMode::ByLayer, None);
    }
    if common.shadow_handle.is_some_and(gone) {
        (common.shadow, common.shadow_handle) = (0, None);
    }
    if common.color.color_handle.is_some_and(gone) {
        (common.color.kind, common.color.index, common.color.color_handle) = (DwgEntityColorKind::ByLayer, 256, None);
    }
    clear(&mut common.full_visual_style_handle, dropped);
    clear(&mut common.face_visual_style_handle, dropped);
    clear(&mut common.edge_visual_style_handle, dropped);
}

fn prune_entity(body: &mut DwgEntityBody, dropped: &BTreeSet<u64>, fallbacks: &Fallbacks) {
    prune_common(body.common_mut(), dropped, fallbacks);
    match body {
        DwgEntityBody::Text(value) => replace(&mut value.style_handle, dropped, fallbacks.text_style),
        DwgEntityBody::MText(value) => replace(&mut value.style_handle, dropped, fallbacks.text_style),
        DwgEntityBody::Attribute(value) | DwgEntityBody::AttributeDefinition(value) => replace(&mut value.style_handle, dropped, fallbacks.text_style),
        DwgEntityBody::Insert(value) => retain(&mut value.attribute_handles, dropped),
        DwgEntityBody::MInsert(value) => retain(&mut value.insert.attribute_handles, dropped),
        DwgEntityBody::Polyline2d(value) => retain(&mut value.vertex_handles, dropped),
        DwgEntityBody::Polyline3d(value) => retain(&mut value.vertex_handles, dropped),
        DwgEntityBody::PolyfaceMesh(value) => retain(&mut value.vertex_handles, dropped),
        DwgEntityBody::Leader(value) => {
            clear(&mut value.annotation_handle, dropped);
            replace(&mut value.dimension_style_handle, dropped, fallbacks.dimension_style);
        }
        DwgEntityBody::Hatch(value) => {
            for handle in value.paths.iter_mut().flat_map(|path| path.boundary_handles.iter_mut()) {
                replace(handle, dropped, None);
            }
        }
        DwgEntityBody::DimensionLinear(value) => prune_dimension(&mut value.dimension.dimension_style_handle, &mut value.dimension.dimension_block_handle, dropped, fallbacks),
        DwgEntityBody::DimensionAligned(value) => prune_dimension(&mut value.dimension.dimension_style_handle, &mut value.dimension.dimension_block_handle, dropped, fallbacks),
        DwgEntityBody::DimensionAngular3Point(value) => prune_dimension(&mut value.dimension.dimension_style_handle, &mut value.dimension.dimension_block_handle, dropped, fallbacks),
        DwgEntityBody::DimensionAngular2Line(value) => prune_dimension(&mut value.dimension.dimension_style_handle, &mut value.dimension.dimension_block_handle, dropped, fallbacks),
        DwgEntityBody::DimensionRadius(value) | DwgEntityBody::DimensionDiameter(value) => prune_dimension(&mut value.dimension.dimension_style_handle, &mut value.dimension.dimension_block_handle, dropped, fallbacks),
        DwgEntityBody::DimensionOrdinate(value) => prune_dimension(&mut value.dimension.dimension_style_handle, &mut value.dimension.dimension_block_handle, dropped, fallbacks),
        DwgEntityBody::Viewport(value) => {
            retain(&mut value.frozen_layer_handles, dropped);
            for reference in [&mut value.clip_boundary_handle, &mut value.named_ucs_handle, &mut value.base_ucs_handle, &mut value.background_handle, &mut value.visual_style_handle, &mut value.shade_plot_handle, &mut value.sun_handle] {
                clear(reference, dropped);
            }
        }
        _ => {}
    }
}

fn prune_dimension(style: &mut u64, block: &mut Option<u64>, dropped: &BTreeSet<u64>, fallbacks: &Fallbacks) {
    replace(style, dropped, fallbacks.dimension_style);
    clear(block, dropped);
}

fn prune_table_control(control: &mut DwgTableControlBody, dropped: &BTreeSet<u64>) {
    let entries = match control {
        DwgTableControlBody::Block(value) => {
            clear(&mut value.model_space_handle, dropped);
            clear(&mut value.paper_space_handle, dropped);
            &mut value.entry_handles
        }
        DwgTableControlBody::Linetype(value) => {
            replace(&mut value.by_block_handle, dropped, None);
            replace(&mut value.by_layer_handle, dropped, None);
            &mut value.entry_handles
        }
        DwgTableControlBody::DimensionStyle(value) => {
            retain(&mut value.additional_handles, dropped);
            &mut value.entry_handles
        }
        DwgTableControlBody::Layer(value) | DwgTableControlBody::TextStyle(value) | DwgTableControlBody::View(value) | DwgTableControlBody::Ucs(value) | DwgTableControlBody::Viewport(value) | DwgTableControlBody::RegisteredApplication(value) => &mut value.entry_handles,
    };
    entries.retain(|entry| !entry.handle.is_some_and(|handle| dropped.contains(&handle)));
}

fn prune_table_record(record: &mut DwgTableRecordBody, dropped: &BTreeSet<u64>) {
    match record {
        DwgTableRecordBody::RegisteredApplication(value) => clear(&mut value.common.xref_handle, dropped),
        DwgTableRecordBody::TextStyle(value) => clear(&mut value.common.xref_handle, dropped),
        DwgTableRecordBody::Layer(value) => {
            for reference in [&mut value.common.xref_handle, &mut value.plot_style_handle, &mut value.material_handle, &mut value.linetype_handle] {
                clear(reference, dropped);
            }
        }
        DwgTableRecordBody::Linetype(value) => {
            clear(&mut value.common.xref_handle, dropped);
            for dash in &mut value.dashes {
                clear(&mut dash.style_handle, dropped);
            }
        }
        DwgTableRecordBody::BlockHeader(value) => {
            clear(&mut value.common.xref_handle, dropped);
            clear(&mut value.layout_handle, dropped);
            retain(&mut value.owned_entity_handles, dropped);
            retain(&mut value.insert_backreference_handles, dropped);
            replace(&mut value.block_entity_handle, dropped, None);
            replace(&mut value.end_block_entity_handle, dropped, None);
        }
        DwgTableRecordBody::Viewport(value) => {
            for reference in [&mut value.common.xref_handle, &mut value.background_handle, &mut value.visual_style_handle, &mut value.sun_handle, &mut value.named_ucs_handle, &mut value.base_ucs_handle] {
                clear(reference, dropped);
            }
        }
        DwgTableRecordBody::DimensionStyle(value) => {
            for reference in [&mut value.common.xref_handle, &mut value.text_style_handle, &mut value.leader_arrow_handle, &mut value.arrow_handle, &mut value.arrow_1_handle, &mut value.arrow_2_handle, &mut value.dimension_linetype_handle, &mut value.extension_1_linetype_handle, &mut value.extension_2_linetype_handle] {
                clear(reference, dropped);
            }
        }
    }
}

/// ✂️ Drops what depends on a `dropped` record, then every remaining reference to one.
pub fn prune_dropped_references(objects: &mut Vec<DwgLogicalObject>, mut dropped: BTreeSet<u64>, lost: &mut Vec<DwgNotice>) {
    if dropped.is_empty() {
        return;
    }
    loop {
        let mut removed = Vec::new();
        objects.retain(|object| {
            let orphaned = needs_dropped(object, &dropped);
            if orphaned {
                removed.push(object.handle);
                lost.push(DwgNotice { handle: object.handle, class_name: object.class_name.clone(), reason: DwgOpaqueReason::UnsupportedContent, detail: "a record it cannot exist without is not loaded".into(), not_loaded: true });
            }
            !orphaned
        });
        if removed.is_empty() {
            break;
        }
        dropped.extend(removed);
    }
    let fallbacks = Fallbacks::of(objects);
    for object in objects {
        clear(&mut object.owner_handle, &dropped);
        clear(&mut object.extension_dictionary_handle, &dropped);
        retain(&mut object.reactor_handles, &dropped);
        retain(&mut object.referenced_handles, &dropped);
        object.extended_data.retain(|data| !dropped.contains(&data.application_handle));
        match object.body.as_mut() {
            Some(DwgLogicalObjectBody::Entity(body)) => prune_entity(body, &dropped, &fallbacks),
            Some(DwgLogicalObjectBody::Dictionary(value)) => {
                value.entries.retain(|entry| !dropped.contains(&entry.handle));
                clear(&mut value.default_entry_handle, &dropped);
            }
            Some(DwgLogicalObjectBody::XRecord(value)) => retain(&mut value.object_id_handles, &dropped),
            Some(DwgLogicalObjectBody::TableControl(value)) => prune_table_control(value, &dropped),
            Some(DwgLogicalObjectBody::TableRecord(value)) => prune_table_record(value, &dropped),
            Some(DwgLogicalObjectBody::SortEntitiesTable(value)) => value.entries.retain(|entry| !dropped.contains(&entry.entity_handle)),
            Some(DwgLogicalObjectBody::Layout(value)) => {
                retain(&mut value.viewport_handles, &dropped);
                for reference in [&mut value.plot_view_handle, &mut value.visual_style_handle, &mut value.active_viewport_handle, &mut value.base_ucs_handle, &mut value.named_ucs_handle] {
                    clear(reference, &dropped);
                }
            }
            Some(DwgLogicalObjectBody::MLeaderStyle(value)) => {
                clear(&mut value.arrow.symbol_handle, &dropped);
                clear(&mut value.block.content_handle, &dropped);
            }
            Some(DwgLogicalObjectBody::TableStyle(value)) => {
                clear(&mut value.template_style_handle, &dropped);
                let style = value.as_mut();
                for cell in [&mut style.table, &mut style.title, &mut style.header, &mut style.data] {
                    clear(&mut cell.content_format.text_style_handle, &dropped);
                    let borders = &mut cell.borders;
                    for border in [&mut borders.top, &mut borders.horizontal_inside, &mut borders.bottom, &mut borders.left, &mut borders.vertical_inside, &mut borders.right].into_iter().flatten() {
                        clear(&mut border.linetype_handle, &dropped);
                    }
                }
            }
            _ => {}
        }
    }
}
