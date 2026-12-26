import sys; sys.path.insert(0,'.'); from edit import edit
X="/Users/ueli/Documents/semio/✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any"
edit(X+"/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs",("            runs: Vec::new(),\n        }),\n    ]\n}",'''            runs: Vec::new(),
        }),
        RasterMutation::ChangeCanvas(semio_s_artifact_raster_raster_mutations_layer_props::change_canvas::ChangeCanvas { expected: Default::default(), canvas: semio_s_artifact_raster_raster_model::RasterCanvas::centered(64, 32) }),
        RasterMutation::ChangeGuides(semio_s_artifact_raster_raster_mutations_layer_props::change_guides::ChangeGuides { expected: Vec::new(), guides: vec![semio_s_artifact_raster_raster_model::RasterGuide { axis: semio_s_artifact_raster_raster_model::RasterGuideAxis::Vertical, position: 4.5 }] }),
        RasterMutation::ChangeLayerClipping(semio_s_artifact_raster_raster_mutations_layer_props::change_layer_clipping::ChangeLayerClipping { layer_id: "l1".into(), clipping: true }),
    ]
}'''))
p=X+"/✏️editor/🎮️commands/🩹️patch-layer/🦀️.rs"
edit(p,('        "locked"=>Some(RasterMutation::ChangeLayerLocked(','        "clipping" => Some(RasterMutation::ChangeLayerClipping(semio_s_artifact_raster_raster_mutations_layer_props::change_layer_clipping::ChangeLayerClipping { layer_id: layer_id.into(), clipping: value.as_bool()? })),\n        "locked"=>Some(RasterMutation::ChangeLayerLocked('),
 ('"visible" | "locked" | "maskPresent"','"visible" | "locked" | "clipping" | "maskPresent"'))
# mutate-raster-1
T=X+"/🧪️tests/🖨️mutate-raster-1"
kinds=["change-canvas","change-guides","change-layer-clipping"]
edit(T+"/🦀️.rs",('    "change-layer-transform",\n];','    "change-layer-transform",\n    "change-canvas",\n    "change-guides",\n    "change-layer-clipping",\n];'))
f=T+"/🥒️.feature"
s=open(f).read()
rows='''      | change-canvas | {"mutation":"changeCanvas","expected":{"x":-256,"y":-256,"width":512,"height":512},"canvas":{"x":-320,"y":-200,"width":640,"height":400}} |
      | change-guides | {"mutation":"changeGuides","expected":[],"guides":[{"axis":"horizontal","position":0},{"axis":"vertical","position":-128.5}]} |
      | change-layer-clipping | {"mutation":"changeLayerClipping","layerId":"brighten","clipping":true} |
'''
import re
ms=[m for m in re.finditer(r'^      \| change-layer-transform \| .*\n',s,re.M)]
assert len(ms)==2,len(ms)
for m in reversed(ms): s=s[:m.end()]+rows+s[m.end():]
a=[m for m in re.finditer(r'^      \| remove-layer-asset +\| refused .*\n',s,re.M)]
assert len(a)==1
s=s[:a[0].end()]+'''      | change-canvas | applied | 🖼️change-canvas | 🖼️resizes |
      | change-guides | applied | 📏️change-guides | 📏️replaces |
      | change-layer-clipping | applied | ✂️change-layer-clipping | ✂️clips |
'''+s[a[0].end():]
open(f,"w").write(s)
