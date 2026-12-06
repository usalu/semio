//! 🪟️ Outliner window body: the entity collections of a document as rows with status glyph, a select action that points checks, properties, model and diagrams at the entity, and add/remove. See [`super`].

use super::*;

/// 🌲️ One outlined collection: document path and bilingual label.
#[derive(Clone, Copy, Debug)]
pub struct OutlinedCollection {
    pub path: &'static str,
    pub label_en: &'static str,
    pub label_de: &'static str,
}

/// 🎯️ The id of the governing check of an entity, the applicable check of the highest utilisation; the outliner select action and the context menu focus action both point at it, so every window resolves it against its own report order.
pub fn governing_check_id(report: &CheckReport, entity_id: &str) -> Option<String> {
    report.checks.iter().filter(|check| check.status != CheckStatus::NotApplicable && !entity_id.is_empty() && check.subject.entity_id == entity_id).max_by(|a, b| a.utilization.total_cmp(&b.utilization)).map(|check| check.id.clone())
}

fn worst_check_id(report: &CheckReport, row: &EntityRow<'_>) -> Option<String> {
    governing_check_id(report, &row.id)
}

fn listed_collections(tree: &DslValue, entities: &[OutlinedCollection], meta_fn: Option<NormFieldMetaFn>, locale: Locale) -> Vec<(String, String)> {
    let mut listed: Vec<(String, String)> = entities.iter().map(|collection| (collection.path.to_string(), chrome(collection.label_en, collection.label_de, locale))).collect();
    if let DslValue::Object(entries) = tree {
        for (key, value) in entries {
            let supporting = matches!(value, DslValue::Array(items) if !items.is_empty() && is_entity_collection(items)) && !entities.iter().any(|collection| collection.path == key);
            if supporting {
                listed.push((key.clone(), field_label(key, resolve_field_meta(key, meta_fn), locale)));
            }
        }
    }
    listed
}

/// 🌲️ The outliner window: one windowed group per non-empty collection, the entity `entities` first, then every other top-level list of entities labelled from the field metadata; selecting a row dispatches `setSelectedCheckId` for the entity's governing check, which every other window follows.
pub fn render_outliner_document(tree: &DslValue, entities: &[OutlinedCollection], meta_fn: Option<NormFieldMetaFn>, context: &OutlinerContext<'_, '_>) -> UiAssemblyResult<BuiltNode> {
    outline(tree, listed_collections(tree, entities, meta_fn, context.locale), meta_fn, context)
}

/// 🗿️ The artifact panel: only the document's entity tree, one windowed group per non-empty collection (entity kinds first, then supporting tables) of bare entity rows with their per-row remove and reorder actions, drag and drop, the interaction domain's selection and at most one empty-state hint; the verdict and summary live in the checks window and the inspection panel.
pub fn render_artifact_tree(tree: &DslValue, entities: &[OutlinedCollection], meta_fn: Option<NormFieldMetaFn>, context: &OutlinerContext<'_, '_>) -> UiAssemblyResult<BuiltNode> {
    let locale = context.locale;
    let groups: Vec<_> = listed_collections(tree, entities, meta_fn, locale).into_iter().filter_map(|(path, label)| {
        let items = tree.get(&path)?.as_array()?;
        (!items.is_empty()).then_some((path, label, items))
    }).collect();
    let panel = PanelTreeBuilder::new("norm-artifact-tree")?.window_section_or_placeholder(
        context.windows,
        "norm-artifact-root",
        Some(norm_ui_label(chrome("Artifact", "Artefakt", locale))?),
        true,
        &groups,
        |(path, label, items)| render_collection_group(context, path, label, items, true, meta_fn, |_| Ok(None)),
        norm_ui_label(chrome("No entities", "Keine Entitäten", locale))?,
    )?;
    match context.state.interaction_domain {
        Some(domain) => panel.interaction_domain(context.controller_id, domain.to_string())?.build(),
        None => panel.build(),
    }
}

fn outline(tree: &DslValue, collections: impl IntoIterator<Item = (String, String)>, meta_fn: Option<NormFieldMetaFn>, context: &OutlinerContext<'_, '_>) -> UiAssemblyResult<BuiltNode> {
    let locale = context.locale;
    let groups: Vec<_> = collections.into_iter().filter_map(|(path, label)| {
        let items = tree.get(&path)?.as_array()?;
        Some((path, label, items))
    }).collect();
    let tree = PanelTreeBuilder::new("norm-outliner-tree")?.window_section(
        context.windows,
        "norm-outliner-root",
        Some(norm_ui_label(chrome("Outliner", "Gliederung", locale))?),
        true,
        &groups,
        |(path, label, items)| render_collection(context, path, label, items, true, meta_fn, |row| {
            let action = match worst_check_id(context.report, row) {
                Some(id) => Some(norm_action(context.controller_id, "setSelectedCheckId", Some(action_args_map(vec![("id", ui_value_text(&id)?)])?))?),
                None => None,
            };
            let id = format!("norm-outliner.{}.select", row.path);
            let label = norm_ui_label(chrome("Select", "Auswählen", locale))?;
            match action {
                Some(action) => tree_item_with_action(id, label, Some(row.title.clone()), action),
                None => tree_item_desc(id, label, Some(row.title.clone())),
            }
        }),
    )?;
    match context.state.interaction_domain {
        Some(domain) => tree.interaction_domain(context.controller_id, domain.to_string())?.build(),
        None => tree.build(),
    }
}
