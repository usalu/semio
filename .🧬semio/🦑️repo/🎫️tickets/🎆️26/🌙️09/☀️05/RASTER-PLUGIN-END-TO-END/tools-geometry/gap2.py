import sys; sys.path.insert(0, sys.argv[1]); from edit import sub
C='🎚️config/🦀️.rs'
sub(C, '''    #[state(config)]
    pub constrain: bool,
}
''', '''    #[state(config)]
    pub constrain: bool,
    /// 📌️ The point of a layer that stays in place under a numeric scale, rotation or skew.
    #[state(config)]
    pub pivot: String,
    /// 🔗️ Whether a numeric scale of one axis scales the other alike.
    #[state(config)]
    pub constrain_transform: bool,
}
''')
sub(C, 'filter: "bicubic".into(), constrain: true } }', 'filter: "bicubic".into(), constrain: true, pivot: "center".into(), constrain_transform: false } }')
sub(C, '''            && RASTER_RESAMPLING_FILTERS.contains(&self.filter.as_str())
''', '''            && RASTER_RESAMPLING_FILTERS.contains(&self.filter.as_str())
            && RASTER_CANVAS_ANCHORS.contains(&self.pivot.as_str())
''')
S='🎚️config/🧬️schema/'
sub(S+'🔗️.graphql', '''  constrain: Boolean! @state(class: CONFIG)
}

type RasterViewAids''', '''  constrain: Boolean! @state(class: CONFIG)
  pivot: String! @state(class: CONFIG)
  constrainTransform: Boolean! @state(class: CONFIG)
}

type RasterViewAids''')
sub(S+'🔣️.json', '"imageWidth", "imageHeight", "anchor", "filter", "constrain"],', '"imageWidth", "imageHeight", "anchor", "filter", "constrain", "pivot", "constrainTransform"],')
sub(S+'🔣️.json', '''        "constrain": { "type": "boolean" }
      }
    },
    "RasterViewAids"''', '''        "constrain": { "type": "boolean" },
        "pivot": { "type": "string", "enum": ["topLeft", "top", "topRight", "left", "center", "right", "bottomLeft", "bottom", "bottomRight"] },
        "constrainTransform": { "type": "boolean" }
      }
    },
    "RasterViewAids"''')
sub(S+'🛰️.proto', '''  bool constrain = 9;
}''', '''  bool constrain = 9;
  string pivot = 10;
  bool constrain_transform = 11;
}''')
T=S+'🟦️.ts'
sub(T, 'anchor:string;filter:string;constrain:boolean}', 'anchor:string;filter:string;constrain:boolean;pivot:string;constrainTransform:boolean}')
sub(T, '"imageHeight","anchor","filter","constrain"]);', '"imageHeight","anchor","filter","constrain","pivot","constrainTransform"]);')
sub(T, 'constrain:rasterRasterConfigGuardBoolean(row.constrain,`${at}.constrain`)};', 'constrain:rasterRasterConfigGuardBoolean(row.constrain,`${at}.constrain`),pivot:rasterRasterConfigGuardMember(row.pivot,`${at}.pivot`,["topLeft","top","topRight","left","center","right","bottomLeft","bottom","bottomRight"]),constrainTransform:rasterRasterConfigGuardBoolean(row.constrainTransform,`${at}.constrainTransform`)};')

O='🎮️commands/📐️set-size-option/🦀️.rs'
sub(O, '''        "anchor" => next.anchor = value.into(),
''', '''        "anchor" => next.anchor = value.into(),
        "pivot" => next.pivot = value.into(),
        "constrainTransform" => {
            next.constrain_transform = match value {
                "toggle" => !next.constrain_transform,
                "true" => true,
                "false" => false,
                _ => return None,
            };
        }
''')

L='🎛️controls/🦀️.rs'
sub(L, '#[path = "🧪️tests/🦀️.rs"]\nmod tests;', '#[path = "🧪️tests/🦀️.rs"]\nmod tests;\n\n#[path = "🧭️placement/🦀️.rs"]\npub mod placement;')

P='🎮️commands/🩹️patch-layer/🦀️.rs'
sub(P, 'use semio_s_artifact_raster_raster_editor_controls::{parameter_of, parameter_value};', 'use semio_s_artifact_raster_raster_editor_controls::placement::{pinned, pivot_point, proportional, skewed_vertically};\nuse semio_s_artifact_raster_raster_editor_controls::{parameter_of, parameter_value};')
sub(P, '''        "width" => {
            let (width, height) = pixel_extent(prior);''', '''        "transformSkewY"=>{
            let expected=layer_transform(prior).clone();
            let transform=RasterTransform::from_affine(skewed_vertically(expected.as_affine(),value.as_f64()?)?);
            Some(RasterMutation::ChangeLayerTransform(semio_s_artifact_raster_raster_mutations_layer_props::change_layer_transform::ChangeLayerTransform {layer_id:layer_id.into(),expected,transform}))
        }
        "width" => {
            let (width, height) = pixel_extent(prior);''')
sub(P, '| "transformRotation" | "transformShearX" => value.as_f64().is_some_and(f64::is_finite),', '| "transformRotation" | "transformShearX" | "transformSkewY" => value.as_f64().is_some_and(f64::is_finite),')
sub(P, '"transformShearX"|"width"|"height")', '"transformShearX"|"transformSkewY"|"width"|"height")')
sub(P, '''/// 🩹️ Parses a `patchLayer`/`patchLayers` wire `value`''', '''/// 📌️ The transform edits of `field` with the chosen pivot kept in place and, if asked, proportions kept.
pub fn anchor_transforms(document: &RasterSnapshot, field: &str, config: &RasterConfig, mut operations: Vec<RasterMutation>) -> Result<Vec<RasterMutation>, Fault> {
    let options = &config.size_options;
    for operation in &mut operations {
        let RasterMutation::ChangeLayerTransform(payload) = operation else { continue };
        let layer = find_layer(&document.layers, &payload.layer_id).ok_or_else(|| Fault::from("raster-layer-not-found"))?;
        let (width, height) = if matches!(layer, RasterLayerNode::Pixel { .. }) { pixel_extent(layer) } else { (0, 0) };
        let pivot = pivot_point(&options.pivot, f64::from(width), f64::from(height)).ok_or_else(|| Fault::from("raster-layer-property-invalid"))?;
        let previous = payload.expected.as_affine();
        let mut next = payload.transform.as_affine();
        if options.constrain_transform {
            next = proportional(previous, next, field);
        }
        payload.transform = RasterTransform::from_affine(pinned(previous, next, pivot));
        semio_s_artifact_raster_raster_mutations_layer_props::change_layer_transform::validate(payload, document).map_err(|code| Fault::from(code.as_str()))?;
    }
    Ok(operations)
}

/// 🩹️ Parses a `patchLayer`/`patchLayers` wire `value`''')
sub(P, '''pub fn handle(payload: &PatchLayer, doc: &ArtifactView<'_, RasterSnapshot>, _cfg''', '''pub fn handle(payload: &PatchLayer, doc: &ArtifactView<'_, RasterSnapshot>, cfg''')
sub(P, '''    let operations = raster_patch_layer_operations(doc.snapshot, std::slice::from_ref(&payload.layer_id), &payload.field, &json_value)?;
''', '''    let operations = raster_patch_layer_operations(doc.snapshot, std::slice::from_ref(&payload.layer_id), &payload.field, &json_value)?;
    let operations = anchor_transforms(doc.snapshot, &payload.field, cfg.snapshot, operations)?;
''')
M='🎮️commands/🧵️patch-layers/🦀️.rs'
sub(M, 'use super::patch_layer::{patch_value_json, raster_patch_layer_operations};', 'use super::patch_layer::{anchor_transforms, patch_value_json, raster_patch_layer_operations};')
sub(M, '_cfg: &ConfigView', 'cfg: &ConfigView')
sub(M, '''&payload.field, &json_value)?;
''', '''&payload.field, &json_value)?;
    let operations = anchor_transforms(doc.snapshot, &payload.field, cfg.snapshot, operations)?;
''')

I='📌️panels/🔍️inspection/🦀️.rs'
sub(I, '''        "transformX" => layer_transform(layer).x.to_string(),''', '''        "transformSkewY" => "0".into(),
        "transformX" => layer_transform(layer).x.to_string(),''')
sub(I, '"transformShearX") { input = input.step(0.01); }', '"transformShearX") { input = input.step(0.01); }\n        if field == "transformSkewY" { input = input.min(-88.0).max(88.0).step(1.0); }')
sub(I, '"transformRotation"|"transformShearX"|"width"|"height"=>!policy.structural,', '"transformRotation"|"transformShearX"|"transformSkewY"|"width"|"height"=>!policy.structural,')
sub(I, '("transformShearX",labels.shear_x)] {transform_rows.push(field_row(field,label,&selected,labels,document)?);}', '("transformShearX",labels.shear_x),("transformSkewY",labels.skew_vertically)] {transform_rows.push(field_row(field,label,&selected,labels,document)?);}\n            transform_rows.extend(size::transform_options(runtime, labels)?);')

Z='📌️panels/🔍️inspection/📐️size/🦀️.rs'
sub(Z, '''/// 🎛️ The rows of the canvas size section and of the image size section.''', '''/// 📌️ The pivot and kept proportions the numeric transform fields apply with.
pub(super) fn transform_options(config: &RasterConfig, labels: &RasterPlayLabels) -> UiAssemblyResult<Vec<BuiltNode>> {
    let form = &config.size_options;
    let names = [labels.anchor_top_left, labels.anchor_top, labels.anchor_top_right, labels.anchor_left, labels.anchor_center, labels.anchor_right, labels.anchor_bottom_left, labels.anchor_bottom, labels.anchor_bottom_right];
    let pivots: Vec<_> = RASTER_CANVAS_ANCHORS.into_iter().zip(names).collect();
    let (action, args) = option("constrainTransform")?;
    let keep = ui::toggle(form.constrain_transform).try_id(format!("{ROOT}.transform-constrain.input")).map_err(|_| capacity())?.try_label(labels.constrain_proportions.as_str()).map_err(|_| capacity())?.try_on_with(Trigger::Change, action, args).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?;
    Ok(vec![choice("transform-pivot", "pivot", labels.transform_pivot, &form.pivot, &pivots)?, row("transform-constrain", labels.constrain_proportions, keep)?])
}

/// 🎛️ The rows of the canvas size section and of the image size section.''')

G='🗣️terminology/🦀️.rs'
line='        shear_x: native_en "Horizontal shear", native_de "Horizontale Scherung", reuse_en "Horizontal shear", reuse_de "Horizontale Scherung";\n'
line2 = line.lstrip()
s=open(G,encoding='utf-8').read()
i=s.index(' shear_x: native_en "Horizontal shear"'); a=s.rfind('\n',0,i)+1; b=s.index('\n',i)+1
old=s[a:b]; assert old.strip().startswith('shear_x:')
pad=old[:len(old)-len(old.lstrip())]
sub(G, old, old+pad+'skew_vertically: native_en "Skew vertically by (°)", native_de "Vertikal neigen um (°)", reuse_en "Skew vertically by (°)", reuse_de "Vertikal neigen um (°)";\n'+pad+'transform_pivot: native_en "Pivot", native_de "Drehpunkt", reuse_en "Pivot", reuse_de "Drehpunkt";\n')
