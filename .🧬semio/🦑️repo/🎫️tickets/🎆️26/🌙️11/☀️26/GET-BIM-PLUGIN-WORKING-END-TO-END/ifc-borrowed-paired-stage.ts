import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated"), from=join(gen,"qt"), out=join(gen,"zw"), sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
if(existsSync(out))throw Error("candidate exists");
const desc=JSON.parse(readFileSync(join(from,"patch-stage.json"),"utf8")),patch=readFileSync(join(from,"input.patch"),"utf8");
if(sha(patch)!==desc.patchSha256)throw Error("qt changed");
const before=new Map<string,Uint8Array>(desc.files.map((r:{path:string;pre:string})=>{const b=readFileSync(resolve(root,r.path));if(sha(b)!==r.pre)throw Error("preimage changed: "+r.path);return [r.path,b]}));
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const images=applyToolingPatchImagesV1(before,patch);for(const r of desc.files)if(sha(images.get(r.path)!)!==r.post)throw Error("qt postimage changed: "+r.path);
const base="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/", ifc=base+"🚪️io/📤️export/🏗️ifc/🦀️.rs", io=base+"🚪️io/🦀️.rs", test=base+"🚪️io/📤️export/🏗️ifc/🧪️tests/🧰️testkit/🦀️.rs";
const once=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("anchor "+a.slice(0,120));return s.replace(a,b)};
let a=Buffer.from(images.get(ifc)!).toString("utf8"),b=Buffer.from(images.get(io)!).toString("utf8"),c=Buffer.from(images.get(test)!).toString("utf8");
const anchor="/// 🏁️ Seals the bytes and identity registry from the same completed export.";
const addition=`/// 🔗️ Holds one immutable model and inference borrow through staged IFC emission and BCF mapping.
pub struct BorrowedIfcBcfExport<'a> {
    model: &'a ModelSnapshot,
    inferred: &'a ModelInference,
    writer: StagedExport,
    artifact: Option<IfcExportArtifact>,
}

impl<'a> BorrowedIfcBcfExport<'a> {
    /// 🌱️ Begins a paired export that cannot switch models between writer stages.
    pub fn new(schema: Schema, model: &'a ModelSnapshot, inferred: &'a ModelInference) -> Self {
        Self { model, inferred, writer: StagedExport::new(schema, model), artifact: None }
    }

    /// ⏱️ Advances one IFC family while retaining the same source borrow.
    pub fn step(&mut self) -> Option<Result<(), String>> {
        if self.artifact.is_some() { return Some(Err("paired IFC export has already finished".into())); }
        match self.writer.step(self.model, self.inferred)? {
            Ok(artifact) => { self.artifact = Some(artifact); Some(Ok(())) }
            Err(error) => Some(Err(error)),
        }
    }

    /// 💬️ Maps issues only against the artifact emitted by this source-bound writer.
    pub fn bcf(&self) -> Result<Vec<u8>, String> {
        self.artifact.as_ref().ok_or_else(|| "paired IFC export has not finished".to_string())?.export_bcf(self.model)
    }
}

`;
a=once(a,anchor,addition+anchor);
b=once(b,"    use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::{IFC_FIELDS, STAGES, StagedExport};","    use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::{BorrowedIfcBcfExport, IFC_FIELDS, STAGES};");
b=once(b,"    let mut writer = StagedExport::new(Schema::Ifc4, model);","    let mut writer = BorrowedIfcBcfExport::new(Schema::Ifc4, model, &inferred);");
b=once(b,`    let artifact = loop {
        progress(BcfProgress::Check)?;
        let result = writer.step(model, &inferred).transpose().map_err(&invalid)?;
        progress(BcfProgress::Complete)?;
        if let Some(result) = result { break result; }
    };
    progress(BcfProgress::Check)?;
    let bytes = artifact.export_bcf(model).map_err(invalid)?;`,`    loop {
        progress(BcfProgress::Check)?;
        let result = writer.step().transpose().map_err(&invalid)?;
        progress(BcfProgress::Complete)?;
        if result.is_some() { break; }
    }
    progress(BcfProgress::Check)?;
    let bytes = writer.bcf().map_err(invalid)?;`);
const marker="#[test]\nfn pure_pairs_follow_the_current_snapshot_even_when_ids_are_unchanged() {";
const newtest=`#[test]
fn borrowed_staged_bcf_uses_one_house_snapshot() {
    use crate::standards::v1::subsets::any::io::export::ifc::{BorrowedIfcBcfExport, model_to_paired_artifacts};
    use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::io::bcf::read_document;
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
    use semio_os_kernel::Inference;
    use super::{from_json_str, JsonMemberPolicy, ModelSnapshot};
    let model: ModelSnapshot = from_json_str(include_str!("../../../../../🖼️assets/🏡️house/📸️snapshot.json"), JsonMemberPolicy::Reject).expect("House");
    let inferred = ModelInference::infer(&model).expect("House infers");
    let mut writer = BorrowedIfcBcfExport::new(Schema::Ifc4, &model, &inferred);
    assert!(writer.bcf().is_err(), "a partial IFC has no paired BCF");
    let mut completed = false;
    for _ in 0..10_000 {
        if let Some(result) = writer.step() { result.expect("staged IFC"); completed = true; break; }
    }
    assert!(completed, "all IFC families complete");
    let actual = read_document(&writer.bcf().expect("staged BCF")).expect("staged archive");
    let expected = model_to_paired_artifacts(Schema::Ifc4, &model).expect("one-borrow reference");
    assert_eq!(actual, read_document(expected.bcf()).expect("reference archive"));
    let Some(Err(error)) = writer.step() else { panic!("completed paired writer must refuse another stage") };
    assert_eq!(error, "paired IFC export has already finished");
}

`;
c=once(c,marker,newtest+marker);
const modified=new Map([[ifc,a],[io,b],[test,c]]);
const section=(p:string,old:string,next:string)=>{if(!old.endsWith("\n")||!next.endsWith("\n")||old.includes("\r")||next.includes("\r"))throw Error("line endings");const x=old.slice(0,-1).split("\n"),y=next.slice(0,-1).split("\n");return `diff --git a/${p} b/${p}\n--- a/${p}\n+++ b/${p}\n@@ -1,${x.length} +1,${y.length} @@\n`+x.map(t=>"-"+t+"\n").join("")+y.map(t=>"+"+t+"\n").join("")};
let count=0;const result=patch.split(/(?=^diff --git )/mu).filter(Boolean).map((part:string)=>{for(const [p,next] of modified)if(part.startsWith(`diff --git a/${p} b/${p}\n`)){count++;return section(p,Buffer.from(before.get(p)!).toString("utf8"),next)}return part}).join("");
if(count!==modified.size)throw Error("section count");
const checked=applyToolingPatchImagesV1(before,result),files=desc.files.map((r:{path:string;pre:string;post:string})=>({...r,post:sha(checked.get(r.path)!)}));
for(const r of files)if(!modified.has(r.path)&&r.post!==desc.files.find((x:{path:string})=>x.path===r.path).post)throw Error("unrelated image changed");
for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed");
mkdirSync(out);writeFileSync(join(out,"input.patch"),result);writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...desc,patchSha256:sha(result),files},null,2)+"\n");
console.log(JSON.stringify({patchSha256:sha(result),files:files.length,changes:files.filter((r:{path:string})=>modified.has(r.path)),verified:true}));
