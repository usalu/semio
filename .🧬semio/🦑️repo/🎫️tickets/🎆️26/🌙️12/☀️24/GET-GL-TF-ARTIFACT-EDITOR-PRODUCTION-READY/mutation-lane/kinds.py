"""🧬️ Specification of the glTF editing mutation kinds; consumed by `generate.py` next to it."""

MAT = [{"name": "Matte"}]
TEX = [{}, {}]

def nodes(n):
    return [{} for _ in range(n)]

def lbl(en, de):
    return {"en": en, "de": de}

U = ("usize", "index")
KINDS = []

def kind(**kw):
    KINDS.append(kw)

def index_field(name, en, de):
    return dict(name=name, rust="usize", ts="bigint", tsp="gltfWireIndex", proto="uint64", gql="Int!", schema={"type": "integer", "minimum": 0}, label=(en, de), widget="stepper", group="target")

def field(name, rust, ts, tsp, proto, gql, schema, en, de, widget=None, group="value"):
    return dict(name=name, rust=rust, ts=ts, tsp=tsp, proto=proto, gql=gql, schema=schema, label=(en, de), widget=widget, group=group)

def nullable(schema):
    return {"anyOf": [schema, {"type": "null"}]}

def text(name, en, de):
    return field(name, "Option<String>", "string | null", "gltfWireNullable(gltfWireString)", "optional string", "String", nullable({"type": "string"}), en, de, "text")

def opt_index(name, en, de):
    return field(name, "Option<usize>", "bigint | null", "gltfWireNullable(gltfWireIndex)", "optional uint64", "Int", nullable({"type": "integer", "minimum": 0}), en, de, "stepper")

def number(name, en, de, **extra):
    return field(name, "f64", "Binary64", "gltfWireNumber", "double", "Float!", dict({"type": "number"}, **extra), en, de, "number")

def vector(name, size, en, de, widget="vector", **extra):
    item = dict({"type": "number"}, **extra)
    return field(name, f"[f64; {size}]", "[" + ", ".join(["Binary64"] * size) + "]", "gltfWireTuple(" + ", ".join(["gltfWireNumber"] * size) + ")", "repeated double", "[Float!]!", {"type": "array", "items": item, "minItems": size, "maxItems": size}, en, de, widget)

def boolean(name, en, de):
    return field(name, "bool", "boolean", "gltfWireBoolean", "bool", "Boolean!", {"type": "boolean"}, en, de, "toggle")

SNAPSHOT_REF = "https://json.schemas.assets.semio-tech.com/s/stdio/gltf/2.0/any/snapshot.json#/$defs/"

def ref(name):
    return {"$ref": SNAPSHOT_REF + name}

PRUNE = boolean("prune", "Drop empty block", "Leeren Block entfernen")

kind(variant="ChangeMaterialName", dir="💎️material/🏷️rename", emoji="🏷️", case="🏷️renames", subset="💎️material",
     en="Change Material Name", de="Materialname ändern",
     fields=[index_field("material", "Material", "Material"), text("value", "Name", "Name")],
     body='''    checked_index(p.material, base.document.materials.len(), "document/materials")?;
    let current = &base.document.materials[p.material].name;
    Ok(GltfDiff { materials: patch(p.material, GltfMaterialDiff { name: (current != &p.value).then(|| p.value.clone()), ..Default::default() }), ..Default::default() })''',
     previous="GltfChangeMaterialNamePayload { material: p.material, value: base.document.materials[p.material].name.clone() }",
     before={"materials": MAT}, payload={"material": 0, "value": "Steel"}, after={"materials": [{"name": "Steel"}]},
     diff={"materials": {"modified": [{"index": 0, "diff": {"name": "Steel"}}]}})

PBR_PATCH = '''    Ok(GltfDiff {{ materials: patch(p.material, GltfMaterialDiff {{ pbr_metallic_roughness: (current != &next).then_some(next), ..Default::default() }}), ..Default::default() }})'''

kind(variant="ChangeMaterialBaseColor", dir="💎️material/🎨️change-base-color", emoji="🎨️", case="🎨️tints", subset="💎️material",
     en="Change Base Color", de="Grundfarbe ändern",
     fields=[index_field("material", "Material", "Material"), vector("value", 4, "Base color", "Grundfarbe", "color", minimum=0, maximum=1), PRUNE],
     imports=["material_animation::pbr_block"],
     body='''    checked_index(p.material, base.document.materials.len(), "document/materials")?;
    unit_interval(&p.value, &format!("document/materials/{}/pbrMetallicRoughness/baseColorFactor", p.material))?;
    let current = &base.document.materials[p.material].pbr_metallic_roughness;
    let next = pbr_block(current, p.prune, |block| block.base_color_factor = p.value);
''' + PBR_PATCH.format(),
     previous="GltfChangeMaterialBaseColorPayload { material: p.material, value: base.document.materials[p.material].pbr_metallic_roughness.clone().unwrap_or_default().base_color_factor, prune: base.document.materials[p.material].pbr_metallic_roughness.is_none() }",
     before={"materials": MAT}, payload={"material": 0, "value": [0.5, 0.25, 0.125, 1.0], "prune": False},
     after={"materials": [{"name": "Matte", "pbrMetallicRoughness": {"baseColorFactor": [0.5, 0.25, 0.125, 1.0]}}]},
     diff={"materials": {"modified": [{"index": 0, "diff": {"pbrMetallicRoughness": {"baseColorFactor": [0.5, 0.25, 0.125, 1.0]}}}]}})

kind(variant="ChangeMaterialMetallicRoughness", dir="💎️material/🪩️change-metallic-roughness", emoji="🪩️", case="🪩️polishes", subset="💎️material",
     en="Change Metallic and Roughness", de="Metallisch und Rauheit ändern",
     fields=[index_field("material", "Material", "Material"), number("metallic", "Metallic", "Metallisch", minimum=0, maximum=1), number("roughness", "Roughness", "Rauheit", minimum=0, maximum=1), PRUNE],
     imports=["material_animation::pbr_block"],
     body='''    checked_index(p.material, base.document.materials.len(), "document/materials")?;
    unit_interval(&[p.metallic, p.roughness], &format!("document/materials/{}/pbrMetallicRoughness", p.material))?;
    let current = &base.document.materials[p.material].pbr_metallic_roughness;
    let next = pbr_block(current, p.prune, |block| {
        block.metallic_factor = p.metallic;
        block.roughness_factor = p.roughness;
    });
''' + PBR_PATCH.format(),
     previous='''{
        let current = base.document.materials[p.material].pbr_metallic_roughness.clone().unwrap_or_default();
        GltfChangeMaterialMetallicRoughnessPayload { material: p.material, metallic: current.metallic_factor, roughness: current.roughness_factor, prune: base.document.materials[p.material].pbr_metallic_roughness.is_none() }
    }''',
     before={"materials": MAT}, payload={"material": 0, "metallic": 0.0, "roughness": 0.25, "prune": False},
     after={"materials": [{"name": "Matte", "pbrMetallicRoughness": {"metallicFactor": 0.0, "roughnessFactor": 0.25}}]},
     diff={"materials": {"modified": [{"index": 0, "diff": {"pbrMetallicRoughness": {"metallicFactor": 0.0, "roughnessFactor": 0.25}}}]}})

kind(variant="ChangeMaterialEmissive", dir="💎️material/💡️change-emissive", emoji="💡️", case="💡️glows", subset="💎️material",
     en="Change Emissive Color", de="Leuchtfarbe ändern",
     fields=[index_field("material", "Material", "Material"), vector("value", 3, "Emissive color", "Leuchtfarbe", "color", minimum=0, maximum=1)],
     body='''    checked_index(p.material, base.document.materials.len(), "document/materials")?;
    unit_interval(&p.value, &format!("document/materials/{}/emissiveFactor", p.material))?;
    let current = base.document.materials[p.material].emissive_factor;
    Ok(GltfDiff { materials: patch(p.material, GltfMaterialDiff { emissive_factor: (current != p.value).then_some(p.value), ..Default::default() }), ..Default::default() })''',
     previous="GltfChangeMaterialEmissivePayload { material: p.material, value: base.document.materials[p.material].emissive_factor }",
     before={"materials": MAT}, payload={"material": 0, "value": [1.0, 0.5, 0.0]},
     after={"materials": [{"name": "Matte", "emissiveFactor": [1.0, 0.5, 0.0]}]},
     diff={"materials": {"modified": [{"index": 0, "diff": {"emissiveFactor": [1.0, 0.5, 0.0]}}]}})

kind(variant="ChangeMaterialAlphaCutoff", dir="💎️material/✂️change-alpha-cutoff", emoji="✂️", case="✂️cuts", subset="💎️material",
     en="Change Alpha Cutoff", de="Alpha-Schwellwert ändern",
     fields=[index_field("material", "Material", "Material"), number("value", "Alpha cutoff", "Alpha-Schwellwert", minimum=0)],
     body='''    checked_index(p.material, base.document.materials.len(), "document/materials")?;
    if !(p.value.is_finite() && p.value >= 0.0) {
        return Err(reject("gltf.mutation.invalid-value", format!("document/materials/{}/alphaCutoff", p.material), "the cutoff must be a finite number of at least 0"));
    }
    let current = base.document.materials[p.material].alpha_cutoff;
    Ok(GltfDiff { materials: patch(p.material, GltfMaterialDiff { alpha_cutoff: (current != p.value).then_some(p.value), ..Default::default() }), ..Default::default() })''',
     previous="GltfChangeMaterialAlphaCutoffPayload { material: p.material, value: base.document.materials[p.material].alpha_cutoff }",
     before={"materials": MAT}, payload={"material": 0, "value": 0.25}, after={"materials": [{"name": "Matte", "alphaCutoff": 0.25}]},
     diff={"materials": {"modified": [{"index": 0, "diff": {"alphaCutoff": 0.25}}]}})

SLOT_EXTRA = '''/// 🧵️ The five texture slots of a material (glTF 2.0 §3.9).
#[derive(semio_framework_value::RetireOwned, Clone, Copy, Debug, PartialEq, Eq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub enum GltfMaterialTextureSlot {
    BaseColor,
    MetallicRoughness,
    Normal,
    Occlusion,
    Emissive,
}

/// 🔎️ The texture reference `material` holds in `slot`, without the slot's own scale or strength.
pub fn bound_texture(material: &GltfMaterial, slot: GltfMaterialTextureSlot) -> Option<GltfTextureInfo> {
    let pbr = material.pbr_metallic_roughness.as_ref();
    match slot {
        GltfMaterialTextureSlot::BaseColor => pbr.and_then(|block| block.base_color_texture.clone()),
        GltfMaterialTextureSlot::MetallicRoughness => pbr.and_then(|block| block.metallic_roughness_texture.clone()),
        GltfMaterialTextureSlot::Normal => material.normal_texture.as_ref().map(|info| GltfTextureInfo { index: info.index, tex_coord: info.tex_coord, extensions: info.extensions.clone(), extras: info.extras.clone() }),
        GltfMaterialTextureSlot::Occlusion => material.occlusion_texture.as_ref().map(|info| GltfTextureInfo { index: info.index, tex_coord: info.tex_coord, extensions: info.extensions.clone(), extras: info.extras.clone() }),
        GltfMaterialTextureSlot::Emissive => material.emissive_texture.clone(),
    }
}
'''

kind(variant="ChangeMaterialTexture", dir="💎️material/🧵️change-texture", emoji="🧵️", case="🧵️binds", subset="💎️material",
     en="Change Material Texture", de="Materialtextur ändern",
     fields=[index_field("material", "Material", "Material"),
             field("slot", "GltfMaterialTextureSlot", "GltfMaterialTextureSlot", "parseGltfMaterialTextureSlot", "GltfMaterialTextureSlotValue", "GltfMaterialTextureSlotValue!", {"type": "string", "enum": ["baseColor", "metallicRoughness", "normal", "occlusion", "emissive"]}, "Texture slot", "Texturplatz", "select", "target"),
             field("binding", "Option<GltfTextureInfo>", "GltfTextureInfo | null", "gltfWireNullable(parseGltfTextureInfo)", "optional GltfTextureBindingV1", "GltfTextureBindingV1Input", nullable(ref("GltfTextureInfo")), "Texture", "Textur"),
             PRUNE],
     imports=["material_animation::pbr_block"], extra=SLOT_EXTRA,
     ts_extra='export type GltfMaterialTextureSlot = "baseColor" | "metallicRoughness" | "normal" | "occlusion" | "emissive";\n\nexport const parseGltfMaterialTextureSlot = gltfWireLiteral("baseColor", "metallicRoughness", "normal", "occlusion", "emissive");\n',
     ts_imports=["gltfWireLiteral"],
     gql_extra="enum GltfMaterialTextureSlotValue { baseColor metallicRoughness normal occlusion emissive }\ninput GltfTextureBindingV1Input { index: Int!, texCoord: Int }",
     proto_extra="enum GltfMaterialTextureSlotValue { GLTF_MATERIAL_TEXTURE_SLOT_VALUE_BASE_COLOR = 0; GLTF_MATERIAL_TEXTURE_SLOT_VALUE_METALLIC_ROUGHNESS = 1; GLTF_MATERIAL_TEXTURE_SLOT_VALUE_NORMAL = 2; GLTF_MATERIAL_TEXTURE_SLOT_VALUE_OCCLUSION = 3; GLTF_MATERIAL_TEXTURE_SLOT_VALUE_EMISSIVE = 4; }\nmessage GltfTextureBindingV1 { uint64 index = 1; uint64 tex_coord = 2; }",
     body='''    checked_index(p.material, base.document.materials.len(), "document/materials")?;
    if let Some(binding) = &p.binding {
        checked_index(binding.index, base.document.textures.len(), "document/textures")?;
    }
    let material = &base.document.materials[p.material];
    let mut diff = GltfMaterialDiff::default();
    match p.slot {
        GltfMaterialTextureSlot::BaseColor | GltfMaterialTextureSlot::MetallicRoughness => {
            let next = pbr_block(&material.pbr_metallic_roughness, p.prune, |block| match p.slot {
                GltfMaterialTextureSlot::BaseColor => block.base_color_texture = p.binding.clone(),
                _ => block.metallic_roughness_texture = p.binding.clone(),
            });
            diff.pbr_metallic_roughness = (material.pbr_metallic_roughness != next).then_some(next);
        }
        GltfMaterialTextureSlot::Normal => {
            let scale = material.normal_texture.as_ref().map_or(1.0, |info| info.scale);
            let next = p.binding.clone().map(|info| GltfNormalTextureInfo { index: info.index, tex_coord: info.tex_coord, scale, extensions: info.extensions, extras: info.extras });
            diff.normal_texture = (material.normal_texture != next).then_some(next);
        }
        GltfMaterialTextureSlot::Occlusion => {
            let strength = material.occlusion_texture.as_ref().map_or(1.0, |info| info.strength);
            let next = p.binding.clone().map(|info| GltfOcclusionTextureInfo { index: info.index, tex_coord: info.tex_coord, strength, extensions: info.extensions, extras: info.extras });
            diff.occlusion_texture = (material.occlusion_texture != next).then_some(next);
        }
        GltfMaterialTextureSlot::Emissive => diff.emissive_texture = (material.emissive_texture != p.binding).then(|| p.binding.clone()),
    }
    Ok(GltfDiff { materials: patch(p.material, diff), ..Default::default() })''',
     inverse_rows='''    let material = &base.document.materials[p.material];
    let pbr_slot = matches!(p.slot, GltfMaterialTextureSlot::BaseColor | GltfMaterialTextureSlot::MetallicRoughness);
    let restore = mutation(GltfChangeMaterialTexturePayload { material: p.material, slot: p.slot, binding: bound_texture(material, p.slot), prune: pbr_slot && material.pbr_metallic_roughness.is_none() });
    let scale = (p.slot == GltfMaterialTextureSlot::Normal && p.binding.is_none()).then(|| material.normal_texture.as_ref().map(|info| info.scale)).flatten().filter(|scale| *scale != 1.0);
    let strength = (p.slot == GltfMaterialTextureSlot::Occlusion && p.binding.is_none()).then(|| material.occlusion_texture.as_ref().map(|info| info.strength)).flatten().filter(|strength| *strength != 1.0);
    let mut rows = Vec::new();
    if let Some(value) = scale {
        rows.push(crate::standards::v2_0::subsets::any::schema::mutations::change_material_normal_scale::mutation(crate::standards::v2_0::subsets::any::schema::mutations::change_material_normal_scale::GltfChangeMaterialNormalScalePayload { material: p.material, value }));
    }
    if let Some(value) = strength {
        rows.push(crate::standards::v2_0::subsets::any::schema::mutations::change_material_occlusion_strength::mutation(crate::standards::v2_0::subsets::any::schema::mutations::change_material_occlusion_strength::GltfChangeMaterialOcclusionStrengthPayload { material: p.material, value }));
    }
    rows.push(restore);
    rows''',
     inverse_from=["change_material_normal_scale::ChangeMaterialNormalScaleMutation", "change_material_occlusion_strength::ChangeMaterialOcclusionStrengthMutation"],
     before={"materials": MAT, "textures": TEX}, payload={"material": 0, "slot": "baseColor", "binding": {"index": 1, "texCoord": 0}, "prune": False},
     after={"materials": [{"name": "Matte", "pbrMetallicRoughness": {"baseColorTexture": {"index": 1}}}], "textures": TEX},
     diff={"materials": {"modified": [{"index": 0, "diff": {"pbrMetallicRoughness": {"baseColorTexture": {"index": 1}}}}]}})

kind(variant="ChangeMaterialNormalScale", dir="💎️material/🏔️change-normal-scale", emoji="🏔️", case="🏔️scales", subset="💎️material",
     en="Change Normal Scale", de="Normalenstärke ändern",
     fields=[index_field("material", "Material", "Material"), number("value", "Normal scale", "Normalenstärke")],
     body='''    checked_index(p.material, base.document.materials.len(), "document/materials")?;
    let path = format!("document/materials/{}/normalTexture", p.material);
    let Some(current) = &base.document.materials[p.material].normal_texture else {
        return Err(reject("gltf.mutation.relation-absent", path, "the material has no normal texture"));
    };
    if !p.value.is_finite() {
        return Err(reject("gltf.mutation.non-finite-value", path, "the scale must be finite"));
    }
    let next = GltfNormalTextureInfo { scale: p.value, ..current.clone() };
    Ok(GltfDiff { materials: patch(p.material, GltfMaterialDiff { normal_texture: (current != &next).then_some(Some(next)), ..Default::default() }), ..Default::default() })''',
     previous="GltfChangeMaterialNormalScalePayload { material: p.material, value: base.document.materials[p.material].normal_texture.as_ref().map_or(1.0, |info| info.scale) }",
     before={"materials": [{"normalTexture": {"index": 0}}], "textures": TEX}, payload={"material": 0, "value": 0.5},
     after={"materials": [{"normalTexture": {"index": 0, "scale": 0.5}}], "textures": TEX},
     diff={"materials": {"modified": [{"index": 0, "diff": {"normalTexture": {"index": 0, "scale": 0.5}}}]}})

kind(variant="ChangeMaterialOcclusionStrength", dir="💎️material/🌘️change-occlusion-strength", emoji="🌘️", case="🌘️dims", subset="💎️material",
     en="Change Occlusion Strength", de="Okklusionsstärke ändern",
     fields=[index_field("material", "Material", "Material"), number("value", "Occlusion strength", "Okklusionsstärke", minimum=0, maximum=1)],
     body='''    checked_index(p.material, base.document.materials.len(), "document/materials")?;
    let path = format!("document/materials/{}/occlusionTexture", p.material);
    let Some(current) = &base.document.materials[p.material].occlusion_texture else {
        return Err(reject("gltf.mutation.relation-absent", path, "the material has no occlusion texture"));
    };
    unit_interval(&[p.value], &path)?;
    let next = GltfOcclusionTextureInfo { strength: p.value, ..current.clone() };
    Ok(GltfDiff { materials: patch(p.material, GltfMaterialDiff { occlusion_texture: (current != &next).then_some(Some(next)), ..Default::default() }), ..Default::default() })''',
     previous="GltfChangeMaterialOcclusionStrengthPayload { material: p.material, value: base.document.materials[p.material].occlusion_texture.as_ref().map_or(1.0, |info| info.strength) }",
     before={"materials": [{"occlusionTexture": {"index": 0}}], "textures": TEX}, payload={"material": 0, "value": 0.5},
     after={"materials": [{"occlusionTexture": {"index": 0, "strength": 0.5}}], "textures": TEX},
     diff={"materials": {"modified": [{"index": 0, "diff": {"occlusionTexture": {"index": 0, "strength": 0.5}}}]}})

PRESENCE_EXTRA = '''/// 🕳️ Absence and a present JSON value of an `extensions` slot.
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "state", rename_all = "camelCase")]
pub enum GltfDataPresence {
    Absent,
    Present { value: GltfJson },
}

/// 🕳️ The presence form of an optional JSON slot.
pub fn presence(value: &Option<GltfJson>) -> GltfDataPresence {
    match value {
        None => GltfDataPresence::Absent,
        Some(value) => GltfDataPresence::Present { value: value.clone() },
    }
}
'''

PRESENCE_SCHEMA = {"oneOf": [
    {"type": "object", "additionalProperties": False, "required": ["state"], "properties": {"state": {"const": "absent", "x-semio-ui": {"label": lbl("Presence", "Vorhandensein")}}}},
    {"type": "object", "additionalProperties": False, "required": ["state", "value"], "properties": {"state": {"const": "present", "x-semio-ui": {"label": lbl("Presence", "Vorhandensein")}}, "value": {"$ref": SNAPSHOT_REF + "GltfJson", "x-semio-ui": {"label": lbl("JSON value", "JSON-Wert")}}}}]}

kind(variant="ChangeMaterialExtensions", dir="💎️material/🧩️change-extensions", emoji="🧩️", case="🧩️extends", subset="💎️material",
     en="Change Material Extensions", de="Materialerweiterungen ändern",
     fields=[index_field("material", "Material", "Material"),
             field("data", "GltfDataPresence", "GltfDataPresence", "parseGltfDataPresence", "GltfMaterialExtensionDataV1", "GltfMaterialExtensionDataV1Input!", {"$ref": "#/$defs/GltfDataPresence"}, "Extension data", "Erweiterungsdaten")],
     defs={"GltfDataPresence": PRESENCE_SCHEMA}, extra=PRESENCE_EXTRA,
     imports=["top_level_collections::texture_references"],
     ts_extra='export type GltfDataPresence =\n  | { state: "absent" }\n  | { state: "present"; value: GltfJson };\n\nexport const parseGltfDataPresence = gltfWireTagged<GltfDataPresence, "state">("state", {\n  absent: gltfWireObject<Extract<GltfDataPresence, { state: "absent" }>>({ state: gltfWireRequired(gltfWireLiteral("absent")) }),\n  present: gltfWireObject<Extract<GltfDataPresence, { state: "present" }>>({ state: gltfWireRequired(gltfWireLiteral("present")), value: gltfWireRequired(parseGltfJson) }),\n});\n',
     ts_imports=["gltfWireLiteral", "gltfWireTagged", "parseGltfJson", "type GltfJson"],
     gql_extra="input GltfMaterialExtensionDataV1Input { state: String!, value: String }",
     proto_extra="message GltfMaterialExtensionDataV1 { string state = 1; string value = 2; }",
     body='''    checked_index(p.material, base.document.materials.len(), "document/materials")?;
    let current = &base.document.materials[p.material].extensions;
    let next = match &p.data {
        GltfDataPresence::Absent => None,
        GltfDataPresence::Present { value } => Some(value.clone()),
    };
    let known = current.as_ref().map(texture_references).unwrap_or_default();
    if let Some(index) = next.as_ref().map(texture_references).unwrap_or_default().into_iter().find(|index| *index >= base.document.textures.len() && !known.contains(index)) {
        return Err(reject("gltf.mutation.reference-out-of-range", format!("document/materials/{}/extensions", p.material), format!("texture {index} does not exist")));
    }
    Ok(GltfDiff { materials: patch(p.material, GltfMaterialDiff { extensions: (current != &next).then_some(next), ..Default::default() }), ..Default::default() })''',
     previous="GltfChangeMaterialExtensionsPayload { material: p.material, data: presence(&base.document.materials[p.material].extensions) }",
     before={"materials": MAT}, payload={"material": 0, "data": {"state": "present", "value": {"type": "object", "members": [["KHR_materials_unlit", {"type": "object", "members": []}]]}}},
     after={"materials": [{"name": "Matte", "extensions": "__JSON__"}]}, json_slot=True,
     diff={"materials": {"modified": [{"index": 0, "diff": {"extensions": "__PRESENCE__"}}]}})

kind(variant="ChangeTexture", dir="🎨️texture/📝️change", emoji="📝️", case="📝️rewires", subset="💎️material",
     en="Change Texture", de="Textur ändern",
     fields=[index_field("texture", "Texture", "Textur"), text("name", "Name", "Name"), opt_index("source", "Image", "Bild"), opt_index("sampler", "Sampler", "Sampler")],
     body='''    checked_index(p.texture, base.document.textures.len(), "document/textures")?;
    if let Some(source) = p.source {
        checked_index(source, base.document.images.len(), "document/images")?;
    }
    if let Some(sampler) = p.sampler {
        checked_index(sampler, base.document.samplers.len(), "document/samplers")?;
    }
    let current = &base.document.textures[p.texture];
    Ok(GltfDiff { textures: patch(p.texture, GltfTextureDiff { name: (current.name != p.name).then(|| p.name.clone()), source: (current.source != p.source).then_some(p.source), sampler: (current.sampler != p.sampler).then_some(p.sampler), ..Default::default() }), ..Default::default() })''',
     previous='''{
        let current = &base.document.textures[p.texture];
        GltfChangeTexturePayload { texture: p.texture, name: current.name.clone(), source: current.source, sampler: current.sampler }
    }''',
     before={"textures": [{}], "images": [{"uri": "a.png"}], "samplers": [{}]}, payload={"texture": 0, "name": "Wood", "source": 0, "sampler": 0},
     after={"textures": [{"name": "Wood", "source": 0, "sampler": 0}], "images": [{"uri": "a.png"}], "samplers": [{}]},
     diff={"textures": {"modified": [{"index": 0, "diff": {"sampler": 0, "source": 0, "name": "Wood"}}]}})

kind(variant="ChangeSampler", dir="🎛️sampler/📝️change", emoji="📝️", case="📝️filters", subset="💎️material",
     en="Change Sampler", de="Sampler ändern",
     fields=[index_field("sampler", "Sampler", "Sampler"), text("name", "Name", "Name"),
             field("mag_filter", "Option<u64>", "bigint | null", "gltfWireNullable(gltfWireIndex)", "optional uint64", "Int", nullable({"type": "integer", "enum": [9728, 9729]}), "Magnification filter", "Vergrößerungsfilter", "select"),
             field("min_filter", "Option<u64>", "bigint | null", "gltfWireNullable(gltfWireIndex)", "optional uint64", "Int", nullable({"type": "integer", "enum": [9728, 9729, 9984, 9985, 9986, 9987]}), "Minification filter", "Verkleinerungsfilter", "select"),
             field("wrap_s", "u64", "bigint", "gltfWireIndex", "uint64", "Int!", {"type": "integer", "enum": [33071, 33648, 10497]}, "Wrap U", "Umbruch U", "select"),
             field("wrap_t", "u64", "bigint", "gltfWireIndex", "uint64", "Int!", {"type": "integer", "enum": [33071, 33648, 10497]}, "Wrap V", "Umbruch V", "select")],
     body='''    checked_index(p.sampler, base.document.samplers.len(), "document/samplers")?;
    let path = format!("document/samplers/{}", p.sampler);
    let wraps = |value: u64| matches!(value, 33071 | 33648 | 10497);
    if !(p.mag_filter.is_none_or(|value| matches!(value, 9728 | 9729)) && p.min_filter.is_none_or(|value| matches!(value, 9728 | 9729 | 9984..=9987)) && wraps(p.wrap_s) && wraps(p.wrap_t)) {
        return Err(reject("gltf.mutation.invalid-value", path, "filters and wrap modes must be glTF 2.0 constants"));
    }
    let current = &base.document.samplers[p.sampler];
    let next = GltfSampler { name: p.name.clone(), mag_filter: p.mag_filter, min_filter: p.min_filter, wrap_s: p.wrap_s, wrap_t: p.wrap_t, ..current.clone() };
    Ok(GltfDiff { samplers: (current != &next).then(|| GltfCollectionDiff { removed: Vec::new(), modified: vec![GltfModified { index: p.sampler, diff: next }], added: Vec::new(), amended: Vec::new() }), ..Default::default() })''',
     previous='''{
        let current = &base.document.samplers[p.sampler];
        GltfChangeSamplerPayload { sampler: p.sampler, name: current.name.clone(), mag_filter: current.mag_filter, min_filter: current.min_filter, wrap_s: current.wrap_s, wrap_t: current.wrap_t }
    }''',
     before={"samplers": [{}]}, payload={"sampler": 0, "name": None, "magFilter": 9728, "minFilter": 9987, "wrapS": 33071, "wrapT": 10497},
     after={"samplers": [{"magFilter": 9728, "minFilter": 9987, "wrapS": 33071}]},
     diff={"samplers": {"modified": [{"index": 0, "diff": {"magFilter": 9728, "minFilter": 9987, "wrapS": 33071}}]}})

kind(variant="ChangeImage", dir="🖼️image/📝️change", emoji="📝️", case="📝️relinks", subset="💎️material",
     en="Change Image", de="Bild ändern",
     fields=[index_field("image", "Image", "Bild"), text("name", "Name", "Name"), text("mime_type", "Media type", "Medientyp"), text("uri", "URI", "URI"), opt_index("buffer_view", "Buffer view", "Pufferansicht")],
     body='''    checked_index(p.image, base.document.images.len(), "document/images")?;
    let path = format!("document/images/{}", p.image);
    let current = &base.document.images[p.image];
    if (current.uri != p.uri || current.buffer_view != p.buffer_view || current.mime_type != p.mime_type) && (p.uri.is_some() && p.buffer_view.is_some() || p.buffer_view.is_some() && p.mime_type.is_none()) {
        return Err(reject("gltf.mutation.invalid-value", path, "an image has a uri or a buffer view with a media type, never both"));
    }
    if let Some(view) = p.buffer_view {
        checked_index(view, base.document.buffer_views.len(), "document/bufferViews")?;
    }
    Ok(GltfDiff { images: patch(p.image, GltfImageDiff { name: (current.name != p.name).then(|| p.name.clone()), mime_type: (current.mime_type != p.mime_type).then(|| p.mime_type.clone()), uri: (current.uri != p.uri).then(|| p.uri.clone()), buffer_view: (current.buffer_view != p.buffer_view).then_some(p.buffer_view), ..Default::default() }), ..Default::default() })''',
     previous='''{
        let current = &base.document.images[p.image];
        GltfChangeImagePayload { image: p.image, name: current.name.clone(), mime_type: current.mime_type.clone(), uri: current.uri.clone(), buffer_view: current.buffer_view }
    }''',
     before={"images": [{"uri": "a.png"}]}, payload={"image": 0, "name": "Bark", "mimeType": "image/png", "uri": "bark.png", "bufferView": None},
     after={"images": [{"uri": "bark.png", "mimeType": "image/png", "name": "Bark"}]},
     diff={"images": {"modified": [{"index": 0, "diff": {"uri": "bark.png", "mimeType": "image/png", "name": "Bark"}}]}})

PERSPECTIVE = {"type": "perspective", "perspective": {"yfov": 0.5, "znear": 0.1}}
kind(variant="ChangeCamera", dir="🎥️camera/📝️change", emoji="📝️", case="📝️reframes", subset="🎥️camera",
     en="Change Camera", de="Kamera ändern",
     fields=[index_field("camera", "Camera", "Kamera"), text("name", "Name", "Name"),
             field("projection", "GltfCameraProjection", "GltfCameraProjection", "parseGltfCameraProjection", "GltfCameraProjectionV1", "GltfCameraProjectionV1Input!", ref("GltfCameraProjection"), "Projection", "Projektion")],
     gql_extra="input GltfCameraProjectionV1Input { type: String!, yfov: Float, aspectRatio: Float, znear: Float!, zfar: Float, xmag: Float, ymag: Float }",
     proto_extra="message GltfCameraProjectionV1 { string type = 1; double yfov = 2; double aspect_ratio = 3; double znear = 4; double zfar = 5; double xmag = 6; double ymag = 7; }",
     body='''    checked_index(p.camera, base.document.cameras.len(), "document/cameras")?;
    let current = &base.document.cameras[p.camera];
    let positive = |value: f64| value.is_finite() && value > 0.0;
    let valid = match &p.projection {
        GltfCameraProjection::Perspective(lens) => positive(lens.yfov) && positive(lens.znear) && lens.zfar.is_none_or(|zfar| zfar.is_finite() && zfar > lens.znear) && lens.aspect_ratio.is_none_or(positive),
        GltfCameraProjection::Orthographic(lens) => lens.xmag.is_finite() && lens.xmag != 0.0 && lens.ymag.is_finite() && lens.ymag != 0.0 && lens.znear.is_finite() && lens.znear >= 0.0 && lens.zfar.is_finite() && lens.zfar > lens.znear,
    };
    if current.projection != p.projection && !valid {
        return Err(reject("gltf.mutation.invalid-value", format!("document/cameras/{}", p.camera), "the projection planes, extents and angles are out of range"));
    }
    let next = GltfCamera { name: p.name.clone(), projection: p.projection.clone(), ..current.clone() };
    Ok(GltfDiff { cameras: (current != &next).then(|| GltfCollectionDiff { removed: Vec::new(), modified: vec![GltfModified { index: p.camera, diff: next }], added: Vec::new(), amended: Vec::new() }), ..Default::default() })''',
     previous="GltfChangeCameraPayload { camera: p.camera, name: base.document.cameras[p.camera].name.clone(), projection: base.document.cameras[p.camera].projection.clone() }",
     before={"cameras": [PERSPECTIVE]}, payload={"camera": 0, "name": "Top", "projection": {"type": "orthographic", "orthographic": {"xmag": 2.0, "ymag": 1.0, "zfar": 100.0, "znear": 0.5}}},
     after={"cameras": [{"type": "orthographic", "orthographic": {"xmag": 2.0, "ymag": 1.0, "zfar": 100.0, "znear": 0.5}, "name": "Top"}]},
     diff={"cameras": {"modified": [{"index": 0, "diff": {"type": "orthographic", "orthographic": {"xmag": 2.0, "ymag": 1.0, "zfar": 100.0, "znear": 0.5}, "name": "Top"}}]}})

def animation(path="translation", sampler=0, node=0, interpolation=None, output=1):
    s = {"input": 0, "output": output}
    if interpolation:
        s["interpolation"] = interpolation
    return [{"channels": [{"sampler": sampler, "target": {"node": node, "path": path}}], "samplers": [s]}]

ACCESSORS = [{"componentType": 5126, "count": 2, "type": "SCALAR"}, {"componentType": 5126, "count": 2, "type": "VEC3"}, {"componentType": 5126, "count": 2, "type": "VEC3"}]

kind(variant="ChangeAnimationName", dir="🎞️animation/🏷️rename", emoji="🏷️", case="🏷️renames", subset="🎞️animation",
     en="Change Animation Name", de="Animationsname ändern",
     fields=[index_field("animation", "Animation", "Animation"), text("value", "Name", "Name")],
     body='''    checked_index(p.animation, base.document.animations.len(), "document/animations")?;
    let current = &base.document.animations[p.animation].name;
    Ok(GltfDiff { animations: patch(p.animation, GltfAnimationDiff { name: (current != &p.value).then(|| p.value.clone()), ..Default::default() }), ..Default::default() })''',
     previous="GltfChangeAnimationNamePayload { animation: p.animation, value: base.document.animations[p.animation].name.clone() }",
     before={"nodes": nodes(1), "accessors": ACCESSORS, "animations": animation()}, payload={"animation": 0, "value": "Walk"},
     after={"nodes": nodes(1), "accessors": ACCESSORS, "animations": [dict(animation()[0], name="Walk")]},
     diff={"animations": {"modified": [{"index": 0, "diff": {"name": "Walk"}}]}})

kind(variant="ChangeAnimationChannel", dir="🎞️animation/🛤️change-channel", emoji="🛤️", case="🛤️retargets", subset="🎞️animation",
     en="Change Animation Channel", de="Animationskanal ändern",
     fields=[index_field("animation", "Animation", "Animation"), index_field("channel", "Channel", "Kanal"), field("sampler", "usize", "bigint", "gltfWireIndex", "uint64", "Int!", {"type": "integer", "minimum": 0}, "Sampler", "Sampler", "stepper"), opt_index("node", "Target node", "Zielknoten"),
             field("path", "GltfAnimationPath", "GltfAnimationPath", "parseGltfAnimationPath", "string", "String!", ref("GltfAnimationPath"), "Animated property", "Animierte Eigenschaft", "select")],
     body='''    checked_index(p.animation, base.document.animations.len(), "document/animations")?;
    let animation = &base.document.animations[p.animation];
    checked_index(p.channel, animation.channels.len(), "document/animations/channels")?;
    checked_index(p.sampler, animation.samplers.len(), "document/animations/samplers")?;
    if let Some(node) = p.node {
        checked_index(node, base.document.nodes.len(), "document/nodes")?;
        if animation.channels.iter().enumerate().any(|(at, other)| at != p.channel && other.target.node == p.node && other.target.path == p.path) {
            return Err(reject("gltf.mutation.duplicate-id", format!("document/animations/{}/channels/{}", p.animation, p.channel), "another channel already animates that node property"));
        }
    }
    let current = &animation.channels[p.channel];
    let next = GltfAnimationChannel { sampler: p.sampler, target: GltfAnimationChannelTarget { node: p.node, path: p.path, ..current.target.clone() }, ..current.clone() };
    let channels = (current != &next).then(|| GltfChannelsDelta::rows(vec![(GltfAnimationChannelKeys::key_of(current), p.channel)], vec![(p.channel, next)], Vec::new()));
    Ok(GltfDiff { animations: patch(p.animation, GltfAnimationDiff { channels, ..Default::default() }), ..Default::default() })''',
     uses=["protocol::list_delta::KeyOf"],
     previous='''{
        let current = &base.document.animations[p.animation].channels[p.channel];
        GltfChangeAnimationChannelPayload { animation: p.animation, channel: p.channel, sampler: current.sampler, node: current.target.node, path: current.target.path }
    }''',
     before={"nodes": nodes(2), "accessors": ACCESSORS, "animations": animation()}, payload={"animation": 0, "channel": 0, "sampler": 0, "node": 1, "path": "scale"},
     after={"nodes": nodes(2), "accessors": ACCESSORS, "animations": animation("scale", node=1)},
     diff="__COMPUTED__")

kind(variant="ChangeAnimationSampler", dir="🎞️animation/📈️change-sampler", emoji="📈️", case="📈️steps", subset="🎞️animation",
     en="Change Animation Sampler", de="Animations-Sampler ändern",
     fields=[index_field("animation", "Animation", "Animation"), index_field("sampler", "Sampler", "Sampler"), field("input", "usize", "bigint", "gltfWireIndex", "uint64", "Int!", {"type": "integer", "minimum": 0}, "Time accessor", "Zeit-Accessor", "stepper"), field("output", "usize", "bigint", "gltfWireIndex", "uint64", "Int!", {"type": "integer", "minimum": 0}, "Value accessor", "Wert-Accessor", "stepper"),
             field("interpolation", "GltfInterpolation", "GltfInterpolation", "parseGltfInterpolation", "string", "String!", ref("GltfInterpolation"), "Interpolation", "Interpolation", "select")],
     body='''    checked_index(p.animation, base.document.animations.len(), "document/animations")?;
    let samplers = &base.document.animations[p.animation].samplers;
    checked_index(p.sampler, samplers.len(), "document/animations/samplers")?;
    checked_index(p.input, base.document.accessors.len(), "document/accessors")?;
    checked_index(p.output, base.document.accessors.len(), "document/accessors")?;
    let current = &samplers[p.sampler];
    let next = GltfAnimationSampler { input: p.input, output: p.output, interpolation: p.interpolation, ..current.clone() };
    let rows = (current != &next).then(|| GltfAnimationSamplersDelta::rows(vec![(GltfAnimationSamplerKeys::key_of(current), p.sampler)], vec![(p.sampler, next)], Vec::new()));
    Ok(GltfDiff { animations: patch(p.animation, GltfAnimationDiff { samplers: rows, ..Default::default() }), ..Default::default() })''',
     uses=["protocol::list_delta::KeyOf"],
     previous='''{
        let current = &base.document.animations[p.animation].samplers[p.sampler];
        GltfChangeAnimationSamplerPayload { animation: p.animation, sampler: p.sampler, input: current.input, output: current.output, interpolation: current.interpolation }
    }''',
     before={"nodes": nodes(1), "accessors": ACCESSORS, "animations": animation()}, payload={"animation": 0, "sampler": 0, "input": 0, "output": 2, "interpolation": "STEP"},
     after={"nodes": nodes(1), "accessors": ACCESSORS, "animations": animation(interpolation="STEP", output=2)},
     diff="__COMPUTED__")

kind(variant="ChangeSkin", dir="🦴️skin/📝️change", emoji="📝️", case="📝️rejoints", subset="🦴️skin",
     en="Change Skin", de="Skin ändern",
     fields=[index_field("skin", "Skin", "Skin"), text("name", "Name", "Name"),
             field("joints", "Vec<usize>", "bigint[]", "gltfWireArray(gltfWireIndex)", "repeated uint64", "[Int!]!", {"type": "array", "items": {"type": "integer", "minimum": 0}, "minItems": 1}, "Joints", "Gelenke", "list"),
             opt_index("skeleton", "Skeleton root", "Skelettwurzel"), opt_index("inverse_bind_matrices", "Inverse bind matrices", "Inverse Bindmatrizen")],
     body='''    checked_index(p.skin, base.document.skins.len(), "document/skins")?;
    let current = &base.document.skins[p.skin];
    let path = format!("document/skins/{}/joints", p.skin);
    if current.joints != p.joints {
        if p.joints.is_empty() || p.joints.iter().enumerate().any(|(at, joint)| p.joints[..at].contains(joint)) {
            return Err(reject("gltf.mutation.invalid-value", path, "a skin needs unique joints"));
        }
        for joint in &p.joints {
            checked_index(*joint, base.document.nodes.len(), "document/nodes")?;
        }
    }
    if let Some(skeleton) = p.skeleton {
        checked_index(skeleton, base.document.nodes.len(), "document/nodes")?;
    }
    if let Some(accessor) = p.inverse_bind_matrices {
        checked_index(accessor, base.document.accessors.len(), "document/accessors")?;
        let matrices = &base.document.accessors[accessor];
        if (current.inverse_bind_matrices != p.inverse_bind_matrices || current.joints != p.joints) && (matrices.kind != GltfAccessorType::Mat4 || matrices.component_type != GltfComponentType::Float || matrices.count < p.joints.len()) {
            return Err(reject("gltf.mutation.invalid-value", path, "inverse bind matrices need one float MAT4 per joint"));
        }
    }
    let joints = (current.joints != p.joints).then(|| GltfRefsDelta::rows(current.joints.iter().enumerate().map(|(at, joint)| (*joint, at)).collect(), p.joints.iter().enumerate().map(|(at, joint)| (at, GltfRef(*joint))).collect(), Vec::new()));
    Ok(GltfDiff { skins: patch(p.skin, GltfSkinDiff { name: (current.name != p.name).then(|| p.name.clone()), joints, skeleton: (current.skeleton != p.skeleton).then_some(p.skeleton), inverse_bind_matrices: (current.inverse_bind_matrices != p.inverse_bind_matrices).then_some(p.inverse_bind_matrices), ..Default::default() }), ..Default::default() })''',
     previous='''{
        let current = &base.document.skins[p.skin];
        GltfChangeSkinPayload { skin: p.skin, name: current.name.clone(), joints: current.joints.clone(), skeleton: current.skeleton, inverse_bind_matrices: current.inverse_bind_matrices }
    }''',
     before={"nodes": nodes(3), "skins": [{"joints": [0, 1]}]}, payload={"skin": 0, "name": "Arm", "joints": [2, 1], "skeleton": 2, "inverseBindMatrices": None},
     after={"nodes": nodes(3), "skins": [{"skeleton": 2, "joints": [2, 1], "name": "Arm"}]},
     diff="__COMPUTED__")

kind(variant="ChangeAccessorName", dir="📐️accessor/🏷️rename", emoji="🏷️", case="🏷️renames", subset="💿️buffer",
     en="Change Accessor Name", de="Accessorname ändern",
     fields=[index_field("accessor", "Accessor", "Accessor"), text("value", "Name", "Name")],
     body='''    checked_index(p.accessor, base.document.accessors.len(), "document/accessors")?;
    let current = &base.document.accessors[p.accessor].name;
    Ok(GltfDiff { accessors: patch(p.accessor, GltfAccessorDiff { name: (current != &p.value).then(|| p.value.clone()), ..Default::default() }), ..Default::default() })''',
     previous="GltfChangeAccessorNamePayload { accessor: p.accessor, value: base.document.accessors[p.accessor].name.clone() }",
     before={"accessors": ACCESSORS[:1]}, payload={"accessor": 0, "value": "times"}, after={"accessors": [dict(ACCESSORS[0], name="times")]},
     diff={"accessors": {"modified": [{"index": 0, "diff": {"name": "times"}}]}})

BUFFERS = [{"byteLength": 4}]
kind(variant="ChangeBufferViewName", dir="🪟️buffer-view/🏷️rename", emoji="🏷️", case="🏷️renames", subset="💿️buffer",
     en="Change Buffer View Name", de="Name der Pufferansicht ändern",
     fields=[index_field("buffer_view", "Buffer view", "Pufferansicht"), text("value", "Name", "Name")],
     body='''    checked_index(p.buffer_view, base.document.buffer_views.len(), "document/bufferViews")?;
    let current = &base.document.buffer_views[p.buffer_view].name;
    Ok(GltfDiff { buffer_views: patch(p.buffer_view, GltfBufferViewDiff { name: (current != &p.value).then(|| p.value.clone()), ..Default::default() }), ..Default::default() })''',
     previous="GltfChangeBufferViewNamePayload { buffer_view: p.buffer_view, value: base.document.buffer_views[p.buffer_view].name.clone() }",
     before={"bufferViews": [{"buffer": 0, "byteLength": 4}], "buffers": BUFFERS}, before_bytes=[[1, 2, 3, 4]], payload={"bufferView": 0, "value": "positions"},
     after={"bufferViews": [{"buffer": 0, "byteLength": 4, "name": "positions"}], "buffers": BUFFERS}, after_bytes=[[1, 2, 3, 4]],
     diff={"bufferViews": {"modified": [{"index": 0, "diff": {"name": "positions"}}]}})

kind(variant="AppendBufferBytes", dir="💿️buffer/📎️append-bytes", emoji="📎️", case="📎️appends", subset="💿️buffer",
     en="Append Buffer Bytes", de="Pufferbytes anhängen",
     fields=[index_field("buffer", "Buffer", "Puffer"),
             field("data", "String", "string", "gltfWireString", "string", "String!", {"type": "string", "contentEncoding": "base64"}, "Bytes (base64)", "Bytes (Base64)", "text"),
             field("buffer_view", "Option<Box<GltfBufferView>>", "GltfBufferView | null", "gltfWireNullable(parseGltfBufferView)", "optional GltfAppendedBufferViewV1", "GltfAppendedBufferViewV1Input", nullable(ref("GltfBufferView")), "Buffer view record", "Pufferansicht-Datensatz")],
     gql_extra="input GltfAppendedBufferViewV1Input { buffer: Int!, byteOffset: Int, byteLength: Int!, byteStride: Int, target: Int, name: String }",
     proto_extra="message GltfAppendedBufferViewV1 { uint64 buffer = 1; uint64 byte_offset = 2; uint64 byte_length = 3; uint64 byte_stride = 4; uint64 target = 5; string name = 6; }",
     imports=["material_animation::resident_buffer"],
     extra_uses=["semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::b64_decode"],
     body='''    let current = resident_buffer(base, p.buffer)?;
    let data = b64_decode(&p.data).map_err(|detail| reject("gltf.mutation.invalid-value", "data", detail))?;
    if data.is_empty() {
        return Err(reject("gltf.mutation.invalid-value", "data", "appended data must not be empty"));
    }
    let mut bytes = current.to_vec();
    bytes.extend_from_slice(&data);
    if let Some(view) = &p.buffer_view {
        if view.buffer != p.buffer || view.byte_offset.checked_add(view.byte_length).is_none_or(|end| end > bytes.len()) {
            return Err(reject("gltf.mutation.reference-out-of-range", "document/bufferViews", "the appended view must lie within the extended buffer"));
        }
    }
    let descriptor = GltfBufferDiff { byte_length: Some(bytes.len()), uri: base.document.buffers[p.buffer].uri.as_ref().map(|_| None), ..Default::default() };
    let mut diff = GltfDiff {
        buffers: patch(p.buffer, descriptor),
        buffer_bytes: Some(GltfCollectionDiff { removed: Vec::new(), modified: vec![GltfModified { index: p.buffer, diff: bytes }], added: Vec::new(), amended: Vec::new() }),
        ..Default::default()
    };
    if let Some(view) = &p.buffer_view {
        diff.buffer_views = Some(GltfCollectionDiff { removed: Vec::new(), modified: Vec::new(), added: vec![GltfAdded { index: base.document.buffer_views.len(), item: (**view).clone() }], amended: Vec::new() });
    }
    Ok(diff)''',
     inverse_rows='''    let buffer = &base.document.buffers[p.buffer];
    vec![crate::standards::v2_0::subsets::any::schema::mutations::truncate_buffer_bytes::mutation(crate::standards::v2_0::subsets::any::schema::mutations::truncate_buffer_bytes::GltfTruncateBufferBytesPayload { buffer: p.buffer, byte_length: buffer.byte_length, remove_buffer_view: p.buffer_view.is_some(), uri: buffer.uri.clone() })]''',
     inverse_from=["truncate_buffer_bytes::TruncateBufferBytesMutation"], no_self_inverse=True,
     before={"buffers": BUFFERS}, before_bytes=[[1, 2, 3, 4]],
     payload={"buffer": 0, "data": "BQYHCA==", "bufferView": {"buffer": 0, "byteOffset": 4, "byteLength": 4}},
     after={"bufferViews": [{"buffer": 0, "byteOffset": 4, "byteLength": 4}], "buffers": [{"byteLength": 8}]}, after_bytes=[[1, 2, 3, 4, 5, 6, 7, 8]],
     diff="__COMPUTED__")

kind(variant="TruncateBufferBytes", dir="💿️buffer/✂️truncate-bytes", emoji="✂️", case="✂️truncates", subset="💿️buffer",
     en="Truncate Buffer Bytes", de="Pufferbytes abschneiden",
     fields=[index_field("buffer", "Buffer", "Puffer"), field("byte_length", "usize", "bigint", "gltfWireIndex", "uint64", "Int!", {"type": "integer", "minimum": 0}, "Kept length", "Verbleibende Länge", "stepper"), boolean("remove_buffer_view", "Remove last buffer view", "Letzte Pufferansicht entfernen"), text("uri", "URI to restore", "Wiederherzustellende URI")],
     imports=["material_animation::resident_buffer", "top_level_collections::require_unreferenced"],
     extra_uses=["semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::b64_encode"],
     body='''    let current = resident_buffer(base, p.buffer)?;
    if p.byte_length >= current.len() {
        return Err(reject("gltf.mutation.position-out-of-range", "buffers", "the kept length must be shorter than the buffer"));
    }
    let views = &base.document.buffer_views;
    let mut kept = views.len();
    if p.remove_buffer_view {
        let Some(last) = views.len().checked_sub(1).filter(|last| views[*last].buffer == p.buffer) else {
            return Err(reject("gltf.mutation.relation-absent", "document/bufferViews", "the last buffer view does not belong to this buffer"));
        };
        require_unreferenced(base, GltfTopLevelFamily::BufferViews, last)?;
        kept = last;
    }
    if views[..kept].iter().any(|view| view.buffer == p.buffer && view.byte_offset.saturating_add(view.byte_length) > p.byte_length) {
        return Err(reject("gltf.reference.in-use", "document/bufferViews", "a buffer view reaches into the removed bytes"));
    }
    let descriptor = &base.document.buffers[p.buffer];
    let mut diff = GltfDiff {
        buffers: patch(p.buffer, GltfBufferDiff { byte_length: Some(p.byte_length), uri: p.uri.clone().filter(|uri| descriptor.uri.as_ref() != Some(uri)).map(Some), ..Default::default() }),
        buffer_bytes: Some(GltfCollectionDiff { removed: Vec::new(), modified: vec![GltfModified { index: p.buffer, diff: current[..p.byte_length].to_vec() }], added: Vec::new(), amended: Vec::new() }),
        ..Default::default()
    };
    if p.remove_buffer_view {
        diff.buffer_views = Some(GltfCollectionDiff { removed: vec![kept], modified: Vec::new(), added: Vec::new(), amended: Vec::new() });
    }
    Ok(diff)''',
     inverse_rows='''    let tail = &base.buffers[p.buffer][p.byte_length..];
    vec![crate::standards::v2_0::subsets::any::schema::mutations::append_buffer_bytes::mutation(crate::standards::v2_0::subsets::any::schema::mutations::append_buffer_bytes::GltfAppendBufferBytesPayload { buffer: p.buffer, data: b64_encode(tail), buffer_view: base.document.buffer_views.last().filter(|_| p.remove_buffer_view).cloned().map(Box::new) })]''',
     inverse_from=["append_buffer_bytes::AppendBufferBytesMutation"], no_self_inverse=True,
     before={"bufferViews": [{"buffer": 0, "byteOffset": 4, "byteLength": 4}], "buffers": [{"byteLength": 8}]}, before_bytes=[[1, 2, 3, 4, 5, 6, 7, 8]],
     payload={"buffer": 0, "byteLength": 4, "removeBufferView": True, "uri": None},
     after={"buffers": BUFFERS}, after_bytes=[[1, 2, 3, 4]],
     diff="__COMPUTED__")
