//! 🧪️ Laws for the CAD typology/model-definition registry — each one mirrors a case in the React
//! renderer's own suite (`⚙️engine/📺️renderer/🧪️tests/🧪️repluserfacingsuggestiondetail/🟦️.tsx`) or in
//! the spatial kernel's typology-style tests, so the two implementations can never drift silently.

use super::*;
use semio_framework_test_fixtures::fixture_path;

//#region 🔖️Assets
#[test]
fn every_model_definition_asset_parses() {
    assert_eq!(list_model_definition_manifests().len(), RAW_MODEL_DEFINITION_ASSETS.iter().map(|assets| assets.len()).sum::<usize>());
    let ids: Vec<&str> = list_model_definition_manifests().iter().map(|row| row.id.as_str()).collect();
    for expected in ["spatial.shape", "aec.building", "aec.building.energy", "aec.building.structure", "aec.building.structure.classic", "aec.building.concrete", "aec.building.structure.fem.line", "aec.building.structure.fem.surface", "aec.building.structure.fem.solid"] {
        assert!(ids.contains(&expected), "missing model definition {expected} in {ids:?}");
    }
}

#[test]
fn every_typology_asset_parses_and_keeps_its_owner() {
    assert_eq!(list_model_definition_typologies().count(), RAW_TYPOLOGY_ASSETS.iter().map(|assets| assets.len()).sum::<usize>());
    assert_eq!(model_definition_id_for_typology("building.building.wall"), Some("aec.building"));
    assert_eq!(model_definition_id_for_typology("energy.energy.baseplate"), Some("aec.building.energy"));
    assert_eq!(model_definition_id_for_typology("nope"), None);
}

#[test]
fn every_label_and_description_carries_english_and_german() {
    let mut texts: Vec<(String, &LocalizedLabel)> = Vec::new();
    for spec in list_model_definition_typologies() {
        texts.push((format!("{}.label", spec.id), &spec.label));
        texts.extend(spec.description.iter().map(|text| (format!("{}.description", spec.id), text)));
    }
    for manifest in list_model_definition_manifests() {
        texts.extend(manifest.label.iter().map(|text| (format!("{}.label", manifest.id), text)));
        texts.extend(manifest.description.iter().map(|text| (format!("{}.description", manifest.id), text)));
    }
    for (owner, spec) in parsed_attribute_definitions() {
        texts.extend(spec.label.iter().map(|text| (format!("{owner}/{}.label", spec.id), text)));
    }
    assert!(texts.len() >= 100, "{} texts read", texts.len());
    for (where_, text) in &texts {
        assert!(!text.has_blank_cell(), "{where_} has a blank language cell");
        assert_ne!(text.resolve(Terminology::Native, Locale::De), "", "{where_}");
    }
    let translated = texts.iter().filter(|(_, text)| text.resolve(Terminology::Native, Locale::En) != text.resolve(Terminology::Native, Locale::De)).count();
    assert!(translated * 100 >= texts.len() * 85, "{translated} of {} texts differ between English and German", texts.len());
}

#[test]
fn asset_names_derive_from_the_native_english_wording_in_every_language() {
    let label = LocalizedLabel::native("Base Plate", "Bodenplatte");
    assert_eq!(typology_asset_name(&label), "Base Plate");
    assert_eq!(typology_construct_interaction_id("a.b.baseplate", &label), "a.b.constructBasePlate");
}

#[test]
fn every_attribute_definition_asset_parses() {
    let building = list_attribute_definitions_for_model_definition("aec.building");
    assert_eq!(building.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(), vec!["aec.building.material", "aec.building.opening"]);
    let material = building.iter().find(|row| row.id == "aec.building.material").expect("material attribute");
    assert_eq!(material.targets, vec!["edge", "wire", "face", "solid"]);
    assert_eq!(material.geometry_selector.as_ref().map(|selector| selector.kinds.clone()), Some(vec!["edge".to_string(), "wire".to_string(), "face".to_string(), "solid".to_string()]));
}
/// 🗂️ LAW: every typology folder on disk (`<model definition>/🗂️typologies/<typology>/`) holds exactly the fixed
/// `🔣️typology.json` — the filename the TS runtime glob and the artifact projection golden
/// (`📚️library/🧫️fixtures/📐️cad-draw-path-projection`, `fixedSourceFilename`) declare — and this registry embeds every one
/// of them byte for byte. A renamed asset used to vanish from the TS registry silently while this one still embedded it.
#[test]
fn every_typology_folder_holds_the_fixed_filename_and_is_embedded() {
    let root = fixture_path!("../../../../../📚️examples/🖼️assets/🏗️modelDefinitions");
    let mut on_disk = Vec::new();
    for model_definition in std::fs::read_dir(&root).expect("model definitions root") {
        let Ok(folders) = std::fs::read_dir(model_definition.expect("model definition").path().join("🗂️typologies")) else {
            continue;
        };
        for folder in folders {
            let folder = folder.expect("typology folder").path();
            let names: Vec<String> = std::fs::read_dir(&folder).expect("typology folder entries").map(|entry| entry.expect("typology entry").file_name().to_string_lossy().into_owned()).collect();
            assert_eq!(names, vec!["🔣️typology.json".to_string()], "{} must hold exactly the fixed 🔣️typology.json", folder.display());
            on_disk.push(std::fs::read_to_string(folder.join("🔣️typology.json")).expect("typology asset"));
        }
    }
    assert_eq!(on_disk.len(), RAW_TYPOLOGY_ASSETS.iter().map(|assets| assets.len()).sum::<usize>(), "typology folders on disk vs embedded typology assets");
    for raw in &on_disk {
        assert!(RAW_TYPOLOGY_ASSETS.iter().flat_map(|assets| assets.iter()).any(|(_, embedded)| embedded == raw), "a typology on disk is not embedded: {}", &raw[..raw.len().min(160)]);
    }
}

//#endregion 🔖️Assets

//#region 🔖️Catalog
#[test]
fn default_model_definition_is_the_manifest_flagged_default() {
    assert_eq!(default_model_definition_id(), "spatial.shape");
}

#[test]
fn shape_model_definition_is_the_one_declaring_kernel_typologies() {
    assert!(is_shape_model_definition(None));
    assert!(is_shape_model_definition(Some("spatial.shape")));
    assert!(!is_shape_model_definition(Some("aec.building")));
    assert!(!is_shape_model_definition(Some("aec.building.energy")));
    assert_eq!(kernel_typology_ids("spatial.shape").map(|map| map.len()), Some(7));
    assert!(kernel_typology_ids("aec.building").is_none());
}

#[test]
fn typologies_are_scoped_to_the_model_definition_that_ships_them() {
    let building: Vec<&str> = list_typologies_for_model_definition("aec.building").into_iter().map(|row| row.id.as_str()).collect();
    assert!(building.contains(&"building.building.wall"));
    assert!(building.contains(&"building.building.beam"));
    assert!(!building.contains(&"energy.energy.hull"));
    let mut concrete: Vec<&str> = list_typologies_for_model_definition("aec.building.concrete").into_iter().map(|row| row.id.as_str()).collect();
    concrete.sort_unstable();
    assert_eq!(concrete, ["building.mushroomcolumn", "building.wall"]);
}

/// 🧪️ React parity: `modelDefinitionTypologyIds` sorts and defaults to the shape definition.
#[test]
fn model_definition_typology_ids_are_sorted_and_default_to_shape() {
    let energy = model_definition_typology_ids(Some("aec.building.energy"));
    let mut sorted = energy.clone();
    sorted.sort();
    assert_eq!(energy, sorted);
    assert_eq!(energy, vec!["energy.energy.baseplate", "energy.energy.externalwall", "energy.energy.hull", "energy.energy.roof", "energy.energy.windows"]);
    assert_eq!(model_definition_typology_ids(None), model_definition_typology_ids(Some("spatial.shape")));
}

#[test]
fn every_definition_is_offered_by_exactly_one_pane() {
    let panes = ["spatial.shape", "aec.building", "aec.building.energy", "aec.building.structure.classic"];
    for manifest in list_model_definition_manifests().iter().filter(|manifest| !list_typologies_for_model_definition(&manifest.id).is_empty()) {
        let offering: Vec<&str> = panes.into_iter().filter(|pane| presented_model_definition_ids(pane).contains(&manifest.id.as_str())).collect();
        assert_eq!(offering.len(), 1, "{} is offered by {offering:?}", manifest.id);
    }
    assert_eq!(presented_model_definition_ids("aec.building"), vec!["aec.building", "aec.building.concrete"]);
    assert_eq!(presented_model_definition_ids("aec.building.structure.classic"), vec!["aec.building.structure.classic", "aec.building.structure.fem.line", "aec.building.structure.fem.solid", "aec.building.structure.fem.surface"]);
    let building = model_definition_typology_ids(Some("aec.building"));
    assert!(["building.mushroomcolumn", "building.wall", "building.building.wall"].iter().all(|id| building.iter().any(|known| known == id)), "{building:?}");
}

#[test]
fn typology_for_interaction_resolves_through_the_interactions_list() {
    assert_eq!(typology_for_interaction("building.building.placeWall").map(|row| row.id.as_str()), Some("building.building.wall"));
    assert_eq!(typology_for_interaction("nope.nope").map(|row| row.id.as_str()), None);
}

/// 🧪️ React parity: `modelDefinitionSelectionEntityKinds` always offers every primitive plus `object`,
/// primitives first, and only widens when an attribute definition targets something else.
#[test]
fn selection_entity_kinds_are_primitives_then_object() {
    let expected = vec![ModelEntityKind::Anchor, ModelEntityKind::Vertex, ModelEntityKind::Edge, ModelEntityKind::Wire, ModelEntityKind::Face, ModelEntityKind::Shell, ModelEntityKind::Solid, ModelEntityKind::Object];
    assert_eq!(model_definition_selection_entity_kinds("spatial.shape"), expected);
    assert_eq!(model_definition_selection_entity_kinds("aec.building"), expected);
    assert_eq!(model_definition_selection_entity_kinds("aec.building.structure"), expected);
}

#[test]
fn every_model_definition_uses_geometry_picking() {
    for row in list_model_definition_manifests() {
        assert!(model_definition_uses_geometry_picking(&row.id));
    }
}
//#endregion 🔖️Catalog

//#region 🔖️Style
/// 🧪️ React parity: `typologyStyleToMaterialProps and typologyStyleCacheKey reflect resolved style`.
#[test]
fn authored_style_survives_resolution_verbatim() {
    let style = resolve_typology_style("structure.structure.onewayreinforcedconcreteslab");
    assert_eq!(style.color, "#8B7355");
    assert_eq!(style.opacity, 0.78);
    assert_eq!(style.edge_color, "#5C4A33");
    assert_eq!(style.pattern.kind, "hatch");
    assert!(typology_style_cache_key(&style).contains("hatch"), "{}", typology_style_cache_key(&style));
    assert_eq!(typology_style_cache_key(&style), "#8B7355|#5C4A33|0.78|hatch|0|0.28|0.035|#3D3226");
}

/// 🧪️ The authored `dots` pattern omits `direction`, so the auto style's `0` must fill it in.
#[test]
fn partial_authored_pattern_falls_back_to_the_auto_style_fields() {
    let style = resolve_typology_style("energy.energy.externalwall");
    assert_eq!(style.pattern.kind, "dots");
    assert_eq!(style.pattern.direction, 0.0);
    assert_eq!(style.pattern.spacing, 0.4);
    assert_eq!(style.pattern.color, "#6B3828");
}

/// 🧪️ Bit-for-bit parity with the TS auto style (FNV-1a over UTF-16 units → golden-angle hue →
/// HSL(0.58, 0.52) → hex), pinned for three typologies that ship no authored `style` block.
#[test]
fn auto_style_reproduces_the_typescript_derivation() {
    let box_style = resolve_typology_style("spatial.shape.primitive.box");
    assert_eq!(box_style.color, "#3eaecc");
    assert_eq!(box_style.edge_color, "#2a768b");
    assert_eq!(box_style.pattern.color, "#338fa7");
    assert_eq!(box_style.opacity, 0.72);
    assert_eq!(box_style.pattern.kind, "none");

    let hull_style = resolve_typology_style("energy.energy.hull");
    assert_eq!(hull_style.color, "#3ecca7");
    assert_eq!(hull_style.edge_color, "#2a8b72");

    let unknown = resolve_typology_style("building.building.wall");
    assert_eq!(unknown.color, "#C4785A", "authored wall style must win over the auto hue");
}

#[test]
fn auto_style_is_defined_for_a_typology_with_no_asset_at_all() {
    let style = resolve_typology_style("made.up.typology");
    assert_eq!(style.opacity, 0.72);
    assert_eq!(style.pattern.kind, "none");
    assert!(style.color.starts_with('#') && style.color.len() == 7);
}

#[test]
fn js_number_drops_the_fraction_of_a_whole_float() {
    assert_eq!(js_number(0.0), "0");
    assert_eq!(js_number(45.0), "45");
    assert_eq!(js_number(0.035), "0.035");
    assert_eq!(js_number(0.78), "0.78");
}
//#endregion 🔖️Style

//#region 🔖️Labels
/// 🧪️ React parity: `spatialTypologyToggleLabel uses typology label pascal case`.
#[test]
fn toggle_label_pascal_cases_the_authored_label() {
    let base_plate = LocalizedLabel::native("Base Plate", "Bodenplatte");
    assert_eq!(spatial_typology_toggle_label("energy.energy.baseplate", Some(&base_plate), Terminology::Native, Locale::En), "BasePlate");
    assert_eq!(spatial_typology_toggle_label("energy.energy.baseplate", Some(&base_plate), Terminology::Native, Locale::De), "Bodenplatte");
    assert_eq!(spatial_typology_toggle_label("spatial.shape.primitive.box", Some(&LocalizedLabel::native("Box", "Quader")), Terminology::Native, Locale::De), "Quader");
}

#[test]
fn toggle_label_falls_back_to_the_typology_tail() {
    let blank = LocalizedLabel::data("   ");
    assert_eq!(spatial_typology_toggle_label("energy.energy.baseplate", None, Terminology::Native, Locale::En), "Baseplate");
    assert_eq!(spatial_typology_toggle_label("energy.energy.baseplate", Some(&blank), Terminology::Native, Locale::De), "Baseplate");
    assert_eq!(spatial_typology_toggle_label("a.b.external-wall", None, Terminology::Native, Locale::En), "ExternalWall");
}

#[test]
fn pascal_from_label_splits_on_every_non_alphanumeric_run() {
    assert_eq!(typology_object_pascal_from_label("External Wall"), "ExternalWall");
    assert_eq!(typology_object_pascal_from_label("one-way  slab_2"), "OneWaySlab2");
    assert_eq!(typology_object_pascal_from_label(""), "");
    assert_eq!(typology_object_pascal_from_label("äußere Wand"), "ÄußereWand");
}
//#endregion 🔖️Labels

//#region 🔖️Construct
#[test]
fn construct_interaction_ids_prefix_with_the_typology_namespace() {
    assert_eq!(typology_construct_interaction_id("energy.energy.baseplate", &LocalizedLabel::native("Base Plate", "Bodenplatte")), "energy.energy.constructBasePlate");
    assert_eq!(typology_construct_interaction_id("wall", &LocalizedLabel::native("Wall", "Wand")), "constructWall");
}

#[test]
fn native_construct_kits_are_the_ones_whose_assets_match_the_derivation() {
    let energy = list_constructable_typologies_for_model_definition("aec.building.energy");
    let ids: Vec<&str> = energy.iter().map(|row| row.id.as_str()).collect();
    assert!(ids.contains(&"energy.energy.baseplate"), "{ids:?}");
    let wall = load_typology("building.building.wall").expect("wall typology");
    assert!(!typology_has_native_construct_kit(wall), "aec.building places walls through placeWall, not a construct kit");
}

//#endregion 🔖️Construct
