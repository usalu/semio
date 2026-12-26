import json,os
X="/Users/ueli/Documents/semio/✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any"
M=X+"/🧬️schema/🧬️mutations"
R="✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations"
def w(p,s):
    os.makedirs(os.path.dirname(p),exist_ok=True); open(p,"w").write(s)
def descriptor(d,kind,name,emoji,variant,tag):
    w(f"{M}/{d}/🔣️.json",json.dumps({"schemaVersion":1,"owner":f"{R}/{d}","semanticKind":kind,"displayName":name,"emoji":emoji,"aggregateVariant":variant,"payloadSchema":"🧬️schema/🔣️.json","textOpcode":kind,"binaryTag":tag,"invertibility":"explicit-mutation","diffParticipation":"detect","outcomeClasses":["applied","no-op","rejected"],"composition":"atomic","requiredLanguageSurfaces":["rust","typescript","graphql","protobuf","json-schema","text","binary"]},indent=2,ensure_ascii=False)+"\n")
def schema(d,kind,title,camel,props):
    w(f"{M}/{d}/🧬️schema/🔣️.json",json.dumps({"$schema":"http://json-schema.org/draft-07/schema#","$id":f"https://json.schemas.assets.semio-tech.com/s/raster/raster/mutation/{kind}/schema.json","title":title,"type":"object","additionalProperties":False,"required":["mutation",*props],"properties":{"mutation":{"const":camel},**props}},indent=2,ensure_ascii=False)+"\n")
def ui(widget,role,en,de,order,**extra):
    return {"widget":widget,"role":role,"label":{"en":en,"de":de},"group":"state","order":order,**extra}
def num(minimum,maximum): return {"type":"number","minimum":minimum,"maximum":maximum}
canvas={"type":"object","additionalProperties":False,"required":["x","y","width","height"],"properties":{"x":num(-1000000,1000000),"y":num(-1000000,1000000),"width":{"type":"integer","minimum":1,"maximum":16384},"height":{"type":"integer","minimum":1,"maximum":16384}}}
guides={"type":"array","maxItems":256,"items":{"type":"object","additionalProperties":False,"required":["axis","position"],"properties":{"axis":{"enum":["horizontal","vertical"]},"position":num(-1000000,1000000)}}}

HEAD='''use semio_s_artifact_raster_raster_diff::{IMPORTS};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
MODEL#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct TYPE {FIELDS}
'''
IMPL='''impl<Op> protocol::MutationKind<RasterSnapshot, Op> for TYPE where Op: protocol::Mutation<RasterSnapshot, Diff = semio_s_artifact_raster_raster_diff::RasterDiff> + From<crate::MOD::TYPE> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "ENTITY", kind: "KIND", record: "RECORD" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("EN", "DE")
    }
    fn target(&self) -> Vec<String> {
        vec![TARGET]
    }
}

impl<Op> protocol::ColdMutationKind<RasterSnapshot, Op> for TYPE where Op: protocol::ColdMutation<RasterSnapshot, ReferenceDiff = semio_s_artifact_raster_raster_diff::RasterDiff> + From<crate::MOD::TYPE> {
    fn diff(&self, base: &RasterSnapshot) -> protocol::MutationOutcome<RasterDiff> {
DIFF    }
    fn inverse(&self, base: &RasterSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(INVERSE)
    }
}
'''
def leaf(d,doc,imports,model,typ,fields,body,sub):
    text=doc+HEAD.replace("IMPORTS",imports).replace("MODEL",model).replace("TYPE",typ).replace("FIELDS",fields)+body+IMPL
    for key in ["DIFF","INVERSE","RECORD","ENTITY","TARGET","KIND","TYPE","MOD","EN","DE"]:
        text=text.replace(key,sub.get(key,typ if key=="TYPE" else key)) if key in sub or key=="TYPE" else text
    w(f"{M}/{d}/🦀️.rs",text)
    w(f"{M}/{d}/🧪️tests/🔣️.cases.json",'{\n  "cases": [\n    "%s"\n  ]\n}\n'%sub["CASE"])

# canvas
leaf("🖼️change-canvas","//! 🖼️ Guarded, undoable changes of the rectangle that export and composite cover.\n","RasterDiff",
 "use semio_s_artifact_raster_raster_model::RasterCanvas;\n","ChangeCanvas","\n    pub expected: RasterCanvas,\n    pub canvas: RasterCanvas,\n",
 '''/// 🚧️ Refuses a rectangle no compositor can cover, then a document whose canvas moved on.
pub fn validate(payload: &ChangeCanvas, base: &RasterSnapshot) -> Result<(), protocol::OutcomeCode> {
    payload.canvas.validate().map_err(|_| protocol::OutcomeCode::Invariant)?;
    if base.canvas != payload.expected { return Err(protocol::OutcomeCode::TargetMismatch); }
    Ok(())
}
''',{"MOD":"change_canvas","ENTITY":"canvas","KIND":"change-canvas","RECORD":"ChangedCanvas","EN":"Change canvas","DE":"Arbeitsfläche ändern","TARGET":'"canvas".into()',"CASE":"🖼️resizes",
 "DIFF":'''        if let Err(reason) = self.canvas.validate() {
            return protocol::MutationOutcome::fatal("mutation.invariant", reason, ["canvas".to_string()]);
        }
        if let Err(code) = validate(self, base) {
            return protocol::MutationOutcome::refuse(code, "The canvas changed before this edit.", ["canvas".to_string()]);
        }
        if self.canvas == base.canvas {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The canvas already has this rectangle.");
        }
        protocol::MutationOutcome::new(RasterDiff { canvas: Some(self.canvas), ..Default::default() })
''',"INVERSE":"if validate(self, base).is_err() || self.canvas == base.canvas { Vec::new() } else { vec![Op::from(Self { expected: self.canvas, canvas: base.canvas })] }"})
descriptor("🖼️change-canvas","change-canvas","Change Canvas","🖼️","ChangeCanvas",26)
schema("🖼️change-canvas","change-canvas","ChangeCanvas","changeCanvas",{
 "expected":{**canvas,"x-semio-ui":ui("group","value","Expected canvas","Erwartete Arbeitsfläche",10)},
 "canvas":{**canvas,"x-semio-ui":ui("group","value","Canvas","Arbeitsfläche",20)}})

# guides
leaf("📏️change-guides","//! 📏️ Guarded, undoable changes of the persisted guide lines.\n","RasterDiff",
 "use semio_s_artifact_raster_raster_model::{validate_raster_guides, RasterGuide};\n","ChangeGuides","\n    pub expected: Vec<RasterGuide>,\n    pub guides: Vec<RasterGuide>,\n",
 '''/// 🚧️ Refuses an unusable guide list, then a document whose guides moved on.
pub fn validate(payload: &ChangeGuides, base: &RasterSnapshot) -> Result<(), protocol::OutcomeCode> {
    validate_raster_guides(&payload.guides).map_err(|_| protocol::OutcomeCode::Invariant)?;
    if base.guides != payload.expected { return Err(protocol::OutcomeCode::TargetMismatch); }
    Ok(())
}
''',{"MOD":"change_guides","ENTITY":"guides","KIND":"change-guides","RECORD":"ChangedGuides","EN":"Change guides","DE":"Hilfslinien ändern","TARGET":'"guides".into()',"CASE":"📏️replaces",
 "DIFF":'''        if let Err(reason) = validate_raster_guides(&self.guides) {
            return protocol::MutationOutcome::fatal("mutation.invariant", reason, ["guides".to_string()]);
        }
        if let Err(code) = validate(self, base) {
            return protocol::MutationOutcome::refuse(code, "The guides changed before this edit.", ["guides".to_string()]);
        }
        if self.guides == base.guides {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The document already has these guides.");
        }
        protocol::MutationOutcome::new(RasterDiff { guides: Some(self.guides.clone()), ..Default::default() })
''',"INVERSE":"if validate(self, base).is_err() || self.guides == base.guides { Vec::new() } else { vec![Op::from(Self { expected: self.guides.clone(), guides: base.guides.clone() })] }"})
descriptor("📏️change-guides","change-guides","Change Guides","📏️","ChangeGuides",27)
schema("📏️change-guides","change-guides","ChangeGuides","changeGuides",{
 "expected":{**guides,"x-semio-ui":ui("list","value","Expected guides","Erwartete Hilfslinien",10)},
 "guides":{**guides,"x-semio-ui":ui("list","value","Guides","Hilfslinien",20)}})

# clipping
leaf("✂️change-layer-clipping","//! ✂️ Undoable changes of a layer's clipping mask flag.\n","diff_patch_layer, RasterDiff",
 "use semio_s_artifact_raster_raster_model::{find_layer, layer_clipping, RasterLayerPatch};\n","ChangeLayerClipping","\n    pub layer_id: String,\n    pub clipping: bool,\n",
 "",{"MOD":"change_layer_clipping","ENTITY":"layer-clipping","KIND":"change-layer-clipping","RECORD":"ChangedLayerClipping","EN":"Change clipping mask","DE":"Schnittmaske ändern","TARGET":"self.layer_id.clone()","CASE":"✂️clips",
 "DIFF":'''        let Some(layer) = find_layer(&base.layers, &self.layer_id) else {
            return protocol::MutationOutcome::refuse(protocol::OutcomeCode::TargetMissing, "The layer does not exist.", [self.layer_id.clone()]);
        };
        if layer_clipping(layer) == self.clipping {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The layer already has this clipping setting.");
        }
        protocol::MutationOutcome::new(diff_patch_layer(&self.layer_id, RasterLayerPatch { clipping: Some(self.clipping), ..Default::default() }))
''',"INVERSE":"find_layer(&base.layers, &self.layer_id).filter(|layer| layer_clipping(layer) != self.clipping).map(|layer| vec![Op::from(Self { layer_id: self.layer_id.clone(), clipping: layer_clipping(layer) })]).unwrap_or_default()"})
descriptor("✂️change-layer-clipping","change-layer-clipping","Change Layer Clipping","✂️","ChangeLayerClipping",28)
schema("✂️change-layer-clipping","change-layer-clipping","ChangeLayerClipping","changeLayerClipping",{
 "layerId":{"type":"string","minLength":1,"x-semio-ui":{"widget":"reference","role":"target","label":{"en":"Layer","de":"Ebene"},"ref":{"kind":"layer","domain":"layers","granularity":"layer"},"group":"target","order":10}},
 "clipping":{"type":"boolean","x-semio-ui":ui("toggle","value","Clipping mask","Schnittmaske",20)}})
