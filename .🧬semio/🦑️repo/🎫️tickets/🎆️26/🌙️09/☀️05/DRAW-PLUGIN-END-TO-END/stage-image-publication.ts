/** 📨 Stages borrowed input and original identity for image publication. */
import {createTwoFilesPatch} from "diff";
const path="✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📥️import-image/🧵️publication/🦀️.rs";
const before=await Bun.file(path).text();
const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("anchor: "+a);return s.replace(a,b);};
let s=before;
s=replace(s,"impl DrawingImagePublicationJob{",`/// 🧾 Borrows validated image metadata for the lifetime of a publication turn.
#[derive(Clone,Copy)]
pub struct ImagePublicationInput<'a>{pub name:Option<&'a str>,pub parent_id:Option<&'a str>,pub insert_index:Option<usize>}
impl<'a> From<&'a super::ImportImage> for ImagePublicationInput<'a>{fn from(input:&'a super::ImportImage)->Self{Self{name:input.name.as_deref(),parent_id:input.parent_id.as_deref(),insert_index:input.insert_index}}}
/// 🪪 Borrows the exact originating operation without copying its variable-length fields.
#[derive(Clone,Copy)]
pub struct ImagePublicationOperation<'a>{pub canonical_base_revision:&'a [u8;32],pub app_instance_id:u32,pub operation_id:u64,pub generation:u64,pub authoring_seed:&'a str}
impl<'a> From<&'a AppOperationContext> for ImagePublicationOperation<'a>{fn from(operation:&'a AppOperationContext)->Self{Self{canonical_base_revision:&operation.canonical_base_revision,app_instance_id:operation.app_instance_id,operation_id:operation.operation_id,generation:operation.generation,authoring_seed:&operation.authoring_seed}}}
impl DrawingImagePublicationJob{`);
s=replace(s,"pub fn new(asset:DrawingImageAsset,operation:&AppOperationContext)->Self{","pub fn new(asset:DrawingImageAsset,operation:&AppOperationContext)->Self{Self::new_original(asset,operation.into())}\n pub fn new_original(asset:DrawingImageAsset,operation:ImagePublicationOperation<'_>)->Self{");
s=replace(s,"fn text_source<'a>(&'a self,input:&'a super::ImportImage)","fn text_source<'a>(&'a self,input:&'a ImagePublicationInput<'_>)");
s=replace(s,"hash.update(&operation.canonical_base_revision)","hash.update(operation.canonical_base_revision)");
for(const name of ["work_demands","advance","take_result"]){
 const sig={work_demands:"pub fn work_demands(&self,input:&super::ImportImage,operation:&AppOperationContext,_maximum_copy_bytes:usize)",advance:"pub fn advance(&mut self,snapshot:&DrawingSnapshot,input:&super::ImportImage,operation:&AppOperationContext,grant:RetainedCloneGrant)",take_result:"pub fn take_result(&mut self,input:&super::ImportImage,operation:&AppOperationContext,grant:RetainedCloneGrant)"}[name]!;
 const args={work_demands:"&self,input:&super::ImportImage,operation:&AppOperationContext,maximum_copy_bytes:usize",advance:"&mut self,snapshot:&DrawingSnapshot,input:&super::ImportImage,operation:&AppOperationContext,grant:RetainedCloneGrant",take_result:"&mut self,input:&super::ImportImage,operation:&AppOperationContext,grant:RetainedCloneGrant"}[name]!;
 const ret={work_demands:"Result<RetirementDemand,ValueError>",advance:"Result<RetainedCloneProgress,ValueError>",take_result:"Result<Option<(DrawingImagePublication,RetainedCloneProgress)>,ValueError>"}[name]!;
 const call={work_demands:"self.work_demands_original(&input.into(),&operation.into(),maximum_copy_bytes)",advance:"self.advance_original(snapshot,&input.into(),&operation.into(),grant)",take_result:"self.take_result_original(&input.into(),&operation.into(),grant)"}[name]!;
 const newSig=sig.replace(name,name+"_original").replace("input:&super::ImportImage","input:&ImagePublicationInput<'_>").replace("operation:&AppOperationContext","operation:&ImagePublicationOperation<'_>");
 s=replace(s,sig,`pub fn ${name}(${args})->${ret}{${call}}\n ${newSig}`);
}
s=s.replaceAll("self.work_demands(input,operation,grant.maximum_copy_bytes)","self.work_demands_original(input,operation,grant.maximum_copy_bytes)");
await Bun.write(new URL("image-publication-candidate.patch",import.meta.url),createTwoFilesPatch("a/"+path,"b/"+path,before,s,"","",{context:3}));
console.log("staged borrowed image publication");
