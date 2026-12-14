import{readFile,writeFile,mkdir}from"node:fs/promises";import{join}from"node:path";import{createHash}from"node:crypto";
let g=join(import.meta.dir,"🗑️generated"),stage="house-paid-wall-override-skip-writer-delta",old="67eccb8ae9a1b7791473c1dc7a4251d83bafaea727ff8e4558cd732b3d9ed831";let u0=JSON.parse(await readFile(join(g,"house-wall-authoring-existing-to-new-delta","updates.json"),"utf8"));let row=u0.find(x=>x[3]===old);if(!row)throw Error("path");let [path,live]=row;let h=x=>createHash("sha256").update(x).digest("hex");let s=await readFile(join(g,"house-wall-authoring-existing-to-new-delta","objects",old),"utf8");if(h(s)!==old)throw Error("old mismatch");function rep(a,b){if(s.split(a).length!==2)throw Error("anchor "+a);s=s.replace(a,b)}
rep("pub enum IfcWallDerivedPredecessor<'a>{Storey(&'a IfcStoreyAuthoring),Wall(&'a IfcWallDerivedAuthoring),Existing(&'a IfcExistingWallAuthoring)}","pub enum IfcWallDerivedPredecessor<'a>{Storey(&'a IfcStoreyAuthoring),Wall(&'a IfcWallDerivedAuthoring),Existing(&'a IfcExistingWallAuthoring),Skip(&'a IfcWallDerivedSkip)}");
rep(`            IfcWallDerivedPredecessor::Existing(previous)=>{
                if previous.ordinal.checked_add(1)!=Some(ordinal)||previous.product>=receipt.product{
                    return Err(ValueError::invariant("wall authoring existing predecessor changed").into());
                }
                previous.frontier_step(graph,nonce,cx)?
            }`,`            IfcWallDerivedPredecessor::Existing(previous)=>{
                if previous.ordinal.checked_add(1)!=Some(ordinal)||previous.product>=receipt.product{
                    return Err(ValueError::invariant("wall authoring existing predecessor changed").into());
                }
                previous.frontier_step(graph,nonce,cx)?
            },
            IfcWallDerivedPredecessor::Skip(previous)=>{
                if previous.ordinal.checked_add(1)!=Some(ordinal)||previous.product>=receipt.product{
                    return Err(ValueError::invariant("wall authoring skip predecessor changed").into());
                }
                previous.frontier_step(graph,nonce,cx)?
            }`);
s+=`
/// 🏷️ Lends a source-authenticated New-wall authored thermal override.
pub trait IfcWallOverrideSource<T:?Sized>{
    fn wall_override_step(&self,read:&SnapshotRead<T>,ordinal:usize,cx:&mut StepContext<'_>)->Result<Option<()>,InferenceWorkFailure>;
}

/// ⏭️ Retains one skipped wall's authenticated occurrence and unchanged graph tail.
#[derive(semio_framework_value::RetireOwned)]
pub struct IfcWallDerivedSkip{nonce:u64,ordinal:usize,product:u64,tail:u64}
impl IfcWallDerivedSkip{
    fn frontier_step(&self,graph:&Ifc,nonce:u64,cx:&mut StepContext<'_>)->Result<Option<u64>,InferenceWorkFailure>{
        if nonce!=self.nonce{return Err(ValueError::invariant("wall override skip graph changed").into());}
        if !cx.charge_work_unit(){return Ok(None);}
        entity_at(graph,self.tail)?;
        Ok(Some(self.tail))
    }
}
impl OriginalIfcWriterStart{
    /// ⏭️ Advances over an explicitly overridden New wall without appending a row.
    pub fn wall_override_skip_step<T:IfcTrueNorthSource+?Sized,P:IfcWallOverrideSource<T>+?Sized>(
        &mut self,read:&SnapshotRead<T>,ordinal:usize,previous:&IfcWallDerivedAuthoring,
        occurrence:&IfcContainmentOccurrence,source:&P,output:&mut Option<IfcWallDerivedSkip>,cx:&mut StepContext<'_>
    )->Result<Option<u64>,InferenceWorkFailure>{
        if cx.is_cancelled(){return Err(InferenceError::Cancelled.into());}
        self.validate_bound_read(read,cx)?;
        if self.schema!=Schema::Ifc4{return Err(ValueError::invariant("wall override skip schema unsupported").into());}
        let nonce=self.graph_nonce.ok_or_else(||ValueError::invariant("wall override skip graph missing"))?;
        let graph=self.writer.as_ref().ok_or_else(||ValueError::invariant("wall override skip writer missing"))?;
        let Some(receipt)=occurrence.receipt_step(self,read,cx)? else{return Ok(None);};
        if receipt.family!=(IfcContainmentFamily::Wall{ordinal})||previous.ordinal.checked_add(1)!=Some(ordinal)||previous.product>=receipt.product{
            return Err(ValueError::invariant("wall override skip occurrence changed").into());
        }
        let Some(tail)=previous.frontier_step(graph,nonce,cx)? else{return Ok(None);};
        if source.wall_override_step(read,ordinal,cx)?.is_none(){return Ok(None);}
        require_tail(graph,tail)?;
        if let Some(owner)=output.as_ref(){
            if (owner.nonce,owner.ordinal,owner.product,owner.tail)!=(nonce,ordinal,receipt.product,tail){
                return Err(ValueError::invariant("wall override skip scope changed").into());
            }
            return owner.frontier_step(graph,nonce,cx);
        }
        if !cx.charge_retained_item(std::mem::size_of::<Option<IfcWallDerivedSkip>>(),0,0)?{return Ok(None);}
        *output=Some(IfcWallDerivedSkip{nonce,ordinal,product:receipt.product,tail});
        Ok(None)
    }
}
`;
let next=h(s),out=join(g,stage);await mkdir(join(out,"objects"),{recursive:true});await writeFile(join(out,"objects",next),s);let u=JSON.stringify([[path,live,old,next]]);await writeFile(join(out,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:h(u),old,live}));
