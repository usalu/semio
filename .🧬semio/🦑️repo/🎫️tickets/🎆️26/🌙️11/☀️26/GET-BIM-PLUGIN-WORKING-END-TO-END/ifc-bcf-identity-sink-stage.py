from pathlib import Path
import contextlib,difflib,hashlib,io,json,runpy
T=Path(__file__).parent
with contextlib.redirect_stdout(io.StringIO()): d=runpy.run_path(str(T/"ifc-bcf-existing-ifc-id-stage.py"))
changes=d["changes"];root=d["ifc"];writer=root/"🧰️writer/🦀️.rs";context=root/"🧾️context/🦀️.rs";api=root/"🦀️.rs"
changes[writer]=writer.read_text()
def replace(p,a,b):
 s=changes[p]
 if s.count(a)!=1:raise ValueError(f"anchor {p}: {a[:80]} found {s.count(a)}")
 changes[p]=s.replace(a,b,1)
replace(writer,"    builder: Part21Builder,","    builder: Option<Part21Builder>,\n    identity_next_id: u64,")
old="    pub fn in_schema(schema: Schema, author: &str, organization: &str, true_north: f64) -> Self {\n        let mut ifc = Self { builder: Part21Builder::new(),"
new="    pub fn in_schema(schema: Schema, author: &str, organization: &str, true_north: f64) -> Self {\n        Self::in_schema_mode(schema, author, organization, true_north, false)\n    }\n\n    pub fn identity_in_schema(schema: Schema, author: &str, organization: &str, true_north: f64) -> Self {\n        Self::in_schema_mode(schema, author, organization, true_north, true)\n    }\n\n    fn in_schema_mode(schema: Schema, author: &str, organization: &str, true_north: f64, identity_only: bool) -> Self {\n        let mut ifc = Self { builder: if identity_only { None } else { Some(Part21Builder::new()) }, identity_next_id: 1,"
replace(writer,old,new)
replace(writer,"        self.builder.alloc(entity, args)","        match &mut self.builder {\n            Some(builder) => builder.alloc(entity, args),\n            None => { let id = self.identity_next_id; self.identity_next_id += 1; id }\n        }")
replace(writer,"        self.builder.build(header)","        self.builder.expect(\"IFC document writer required\").build(header)")
old="    /// ▶️ Continues an export from the state a stage left."
new="    /// 🪪️ Starts the existing emission stages without retaining STEP instances.\n    pub fn new_identity(schema: Schema, model: &\'a ModelSnapshot, inferred: &\'a ModelInference) -> Self {\n        let mut staged = Staged::new(schema, model);\n        let north = model.sites.values().next().map_or(0.0, |site| site.true_north);\n        staged.ifc = Ifc::identity_in_schema(schema, &model.project.author, &model.project.organization, north);\n        Self::resume(model, inferred, staged)\n    }\n\n"+old
replace(context,old,new)
old="/// 🏗️ Exports one IFC file together with its actual emitted authored products."
new="/// 🪪️ Prototype: executes the same IFC emission stages without retaining STEP instances.\npub fn inferred_identity_projection(schema: Schema, model: &ModelSnapshot, inferred: &ModelInference) -> Result<BTreeMap<String, String>, String> {\n    let mut export = Export::new_identity(schema, model, inferred);\n    for (_, stage) in STAGES { stage(&mut export); }\n    if !export.links.identity_errors.is_empty() { return Err(export.links.identity_errors.join(\"; \")); }\n    Ok(export.links.authored_guids)\n}\n\n"+old
replace(api,old,new)
parity = """#[test]
fn identity_sink_matches_emitted_house_in_both_schemas() {
    use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::{inferred_identity_projection, inferred_to_artifact, IFC_FIELDS};

    let mut skipped = house();
    skipped.walls.get_mut("w-free").expect("free wall").wall_type = "missing".into();
    for (model, has_free_wall) in [(house(), true), (skipped, false)] {
        inference::probe::<IFC_FIELDS, _>(None, &model, |inferred| {
            for schema in [Schema::Ifc2x3, Schema::Ifc4] {
                let identities = inferred_identity_projection(schema, &model, inferred).expect("identity projection");
                let artifact = inferred_to_artifact(schema, &model, inferred).expect("IFC artifact");
                assert_eq!(&identities, artifact.authored_guids());
                assert_eq!(identities.contains_key("w-free"), has_free_wall);
                let (document, notes) = inferred_to_part21(schema, &model, inferred);
                assert_eq!(encode(schema, document).expect("ordinary IFC encoding").as_slice(), artifact.bytes());
                assert_eq!(notes.as_slice(), artifact.notes());

                let decoded = match schema {
                    Schema::Ifc2x3 => codec::decode_document(artifact.bytes()).expect("IFC2X3 decode"),
                    Schema::Ifc4 => codec::decode_ifc4(artifact.bytes()).expect("IFC4 decode"),
                };
                let wall_guids: Vec<_> = ["IFCWALL", "IFCWALLSTANDARDCASE"].into_iter()
                    .flat_map(|entity| rows(&decoded, entity))
                    .filter(|(_, args)| string(args, 7).as_deref() == Some("w-south"))
                    .map(|(_, args)| string(args, 0).expect("wall GUID"))
                    .collect();
                assert_eq!(wall_guids.len(), 1, "{schema:?}: one emitted south wall");
                assert_eq!(identities.get("w-south"), wall_guids.first());
                assert_eq!(wall_guids[0], "2_vLPAMaC$hsmSKif007b4");
                if has_free_wall {
                    assert_eq!(identities.get("w-free").map(String::as_str), Some("2n4yBqy0dN62LEZzD3Ap1b"));
                }
            }
        }).expect("house infers for IFC");
    }
}

"""
viewer = root/"🧪️tests/🔭️schema4/🦀️.rs"
anchor = "#[test]\nfn the_house_exports_to_ifc4_without_skipping_anything()"
replace(viewer, anchor, parity + anchor)
sha=lambda b:hashlib.sha256(b).hexdigest();patch=[];hashes={}
for p,after in changes.items():
 path=p.as_posix()
 if p.is_absolute() or any(not part or part in (".","..") for part in path.split("/")) or any(c.isspace() or c in ":\\" for c in path):raise ValueError(f"invalid relative patch path: {path}")
 before=p.read_bytes().decode("utf-8")
 if any("\r" in value or (value and not value.endswith("\n")) for value in (before,after)):raise ValueError(f"invalid patch line endings: {path}")
 hashes[path]={"pre":sha(before.encode()),"post":sha(after.encode())}
 section=list(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile="a/"+path,tofile="b/"+path))
 if not section:raise ValueError(f"unchanged patch path: {path}")
 patch.append(f"diff --git a/{path} b/{path}\n");patch.extend(section)
g=T/"🗑️generated";data="".join(patch).encode();(g/"ifc-bcf-identity-sink-incomplete.patch").write_bytes(data);(g/"ifc-bcf-identity-sink-hashes.json").write_text(json.dumps(hashes,ensure_ascii=False,indent=2)+"\n");print(json.dumps({"files":len(changes),"sha256":sha(data),"status":"prototype not connected to caller and not typechecked"}))
