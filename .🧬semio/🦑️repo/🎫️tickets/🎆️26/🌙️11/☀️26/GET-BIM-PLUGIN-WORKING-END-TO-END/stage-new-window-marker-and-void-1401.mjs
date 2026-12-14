import {writeFileSync,mkdirSync} from "node:fs";
import {createHash} from "node:crypto";
const g=import.meta.dir+"/🗑️generated";
const stage=process.argv[2]??"house-paid-new-window-subset-and-void-1401-delta";
const h=b=>createHash("sha256").update(b).digest("hex");
const inventory=JSON.parse(await Bun.file(g+"/bim-build-1358/inventory.json").text());
const updates=[];
const dir=g+"/"+stage;
mkdirSync(dir+"/objects",{recursive:true});
function only(s,a,b){
 if(s.split(a).length!==2)throw Error("anchor "+a);
 return s.replace(a,b);
}
function range(s,begin,end,edit){
 const a=s.indexOf(begin),b=s.indexOf(end,a+begin.length);
 if(a<0||b<0)throw Error("section "+begin);
 return s.slice(0,a)+edit(s.slice(a,b))+s.slice(b);
}
async function stageFile(suffix,prior,edit){
 const [p,live,hash]=inventory.find(x=>x[0].endsWith(suffix));
 if(hash!==prior)throw Error("inventory preimage changed");
 const s=await Bun.file(g+"/bim-build-1358/objects/"+hash).text();
 if(h(s)!==prior)throw Error("source preimage changed");
 const next=edit(s), digest=h(next);
 writeFileSync(dir+"/objects/"+digest,next,{flag:"wx"});
 updates.push([p,live,prior,digest]);
}
await stageFile("🏷️first-wall-derived-authoring/🦀️.rs","9b327022a64bd57c6baf2c91dbcdad444d33c43279c8b92434bca2b6287a9c37",s=>range(s,"pub trait IfcNewWindowAuthoringSource","/// 🌡️ Lends the completed original first-wall",s=>{
 s=only(s,"Result<Option<()>,InferenceWorkFailure>;","Result<Option<u8>,InferenceWorkFailure>;");
 s=only(s,"nonce:u64,ordinal:usize,predecessor:u64,product:u64,","nonce:u64,ordinal:usize,predecessor_ordinal:usize,predecessor:u64,product:u64,scan:usize,markers:u8,");
 s=only(s,"impl IfcNewWindowAuthoring{",`fn new_window_marker_text(mask:u8)->Option<&'static str>{
    match mask {
        0=>Some(""),
        1=>Some("Pset_WindowCommon.ThermalTransmittance"),
        2=>Some("Pset_WindowCommon.GlazingAreaFraction"),
        3=>Some("Pset_WindowCommon.ThermalTransmittance,Pset_WindowCommon.GlazingAreaFraction"),
        4=>Some("Pset_DoorWindowGlazingType.SolarHeatGainTransmittance"),
        5=>Some("Pset_WindowCommon.ThermalTransmittance,Pset_DoorWindowGlazingType.SolarHeatGainTransmittance"),
        6=>Some("Pset_WindowCommon.GlazingAreaFraction,Pset_DoorWindowGlazingType.SolarHeatGainTransmittance"),
        7=>Some(WINDOW_MARKER),
        _=>None,
    }
}
impl IfcNewWindowAuthoring{`);
 s=only(s,"        let Some(id)=self.ids[2] else{return Ok(None);};",`        if self.scan!=self.ordinal{return Ok(None);}
        if self.markers==0 {
            if !cx.charge_work_unit(){return Ok(None);}
            entity_at(graph,self.predecessor)?;
            return Ok(Some(self.predecessor));
        }
        let Some(id)=self.ids[2] else{return Ok(None);};`);
 s=only(s,"==Some(WINDOW_MARKER),", "==new_window_marker_text(self.markers),");
 const a=s.indexOf("        let predecessor=match prior{");
 const b=s.indexOf("        let (key,_)",a);
 if(a<0||b<0)throw Error("window predecessor section");
 s=s.slice(0,a)+`        let (predecessor_ordinal,predecessor_product,predecessor)=match prior{
            IfcNewWindowAuthoringPredecessor::Existing(previous)=>(previous.ordinal,previous.product,previous.frontier_step(graph,nonce,cx)?),
            IfcNewWindowAuthoringPredecessor::New(previous)=>(previous.ordinal,previous.product,previous.frontier_step(graph,nonce,cx)?),
            IfcNewWindowAuthoringPredecessor::Door(previous)=>(previous.ordinal,previous.product,previous.frontier_step(graph,nonce,cx)?),
        };
        let Some(predecessor)=predecessor else{return Ok(None);};
        if predecessor_ordinal>=ordinal||predecessor_product>=receipt.product{
            return Err(ValueError::invariant("new window predecessor order changed").into());
        }
`+s.slice(b);
 s=only(s,"        if source.window_derived_step(read,ordinal,cx)?.is_none(){return Ok(None);}",`        let Some(markers)=source.window_derived_step(read,ordinal,cx)? else{return Ok(None);};
        let marker_text=new_window_marker_text(markers).ok_or_else(||ValueError::invariant("new window markers invalid"))?;`);
 s=only(s,"IfcNewWindowAuthoring{nonce,ordinal,predecessor,product:receipt.product,ids:[None;3],pending:None,", "IfcNewWindowAuthoring{nonce,ordinal,predecessor_ordinal,predecessor,product:receipt.product,scan:predecessor_ordinal+1,markers,ids:[None;3],pending:None,");
 s=only(s,"(owner.nonce,owner.ordinal,owner.predecessor,owner.product)!=(nonce,ordinal,predecessor,receipt.product)", "(owner.nonce,owner.ordinal,owner.predecessor_ordinal,owner.predecessor,owner.product,owner.markers)!=(nonce,ordinal,predecessor_ordinal,predecessor,receipt.product,markers)");
 s=only(s,"        let Some(stage)=owner.ids.iter().position(Option::is_none) else{return owner.frontier_step(graph,nonce,cx);};",`        if owner.scan<ordinal{
            require_tail(graph,predecessor)?;
            if !cx.charge_work_unit(){return Ok(None);}
            if model.ifc_opening_is_unfilled_at(owner.scan)!=Some(true){
                return Err(ValueError::invariant("new window skipped opening must be unfilled").into());
            }
            if cx.charge_retained_item(std::mem::size_of::<usize>(),0,0)?{owner.scan+=1;}
            return Ok(None);
        }
        if markers==0{return owner.frontier_step(graph,nonce,cx);}
        let Some(stage)=owner.ids.iter().position(Option::is_none) else{return owner.frontier_step(graph,nonce,cx);};`);
 return only(s,"IfcAuthoringValue::Label(WINDOW_MARKER)","IfcAuthoringValue::Label(marker_text)");
}));
await stageFile("🦴️original-structural-analysis/🦀️.rs","735a8a201e1cbfbbd6ca21584036cf76409cd842dc07fbb1098e085fffe5db84",s=>{
 s=range(s,"impl OriginalWindowThermalMarker","/// 🪟 Joins the inherited host phase",s=>{
  s=only(s,"if self.phase==4{return Ok(true);}","if matches!(self.phase,4|5){return Ok(true);}");
  s=only(s,'{return Err(ValueError::invariant("window thermal type has no value").into());}',`{
                if !cx.charge_retained_item(std::mem::size_of::<u8>(),0,0)?{return Ok(false);}
                self.phase=5;return Ok(true);
            }`);
  s=only(s,'if same&&self.byte==a.len()&&self.phase==3{return Err(ValueError::invariant("authored window thermal override exists").into());}',`if same&&self.byte==a.len()&&self.phase==3{
            if !cx.charge_retained_item(std::mem::size_of::<u8>(),0,0)?{return Ok(false);}
            self.phase=5;return Ok(true);
        }`);
  return only(s,`        self.scope(read,ordinal,cx)?;if self.marker!=marker{return Err(ValueError::invariant("window thermal marker changed").into());}if !cx.charge_work_unit(){return Ok(None);}Ok((self.phase==4).then_some(()))
    }`,`        match self.view_derivation_step(read,ordinal,marker,cx)?{
            None=>Ok(None),
            Some(true)=>Ok(Some(())),
            Some(false)=>Err(ValueError::invariant("window thermal marker is not derived").into()),
        }
    }
    fn view_derivation_step(&self,read:&IfcSnapshotRead,ordinal:usize,marker:u8,cx:&mut StepContext<'_>)->Result<Option<bool>,InferenceWorkFailure>{
        self.scope(read,ordinal,cx)?;
        if self.marker!=marker{return Err(ValueError::invariant("window thermal marker changed").into());}
        if !cx.charge_work_unit(){return Ok(None);}
        Ok(match self.phase{4=>Some(true),5=>Some(false),_=>None})
    }`);
 });
 return range(s,"impl IfcNewWindowAuthoringSource<ModelSnapshot>","impl StagedExport{",s=>{
  s=only(s,"Result<Option<()>,InferenceWorkFailure>","Result<Option<u8>,InferenceWorkFailure>");
  return only(s,`        for (marker,source) in self.thermal.iter().enumerate(){
            if source.view_marker_step(read,ordinal,marker as u8,cx)?.is_none(){return Ok(None);}
        }
        Ok(Some(()))`,`        if !cx.charge_work_unit(){return Ok(None);}
        let model=read.try_get().ok_or_else(||ValueError::invariant("window authoring source retired"))?;
        let (_,opening)=model.openings.get_index(ordinal).ok_or_else(||ValueError::invariant("window authoring opening missing"))?;
        if opening.flip_hand{return Err(ValueError::invariant("window authoring requires right-handed occurrence").into());}
        let mut markers=0;
        for (marker,source) in self.thermal.iter().enumerate(){
            let Some(derived)=source.view_derivation_step(read,ordinal,marker as u8,cx)? else{return Ok(None);};
            if derived{markers|=1<<marker;}
        }
        Ok(Some(markers))`);
 });
});
const manifest=JSON.stringify(updates);
writeFileSync(dir+"/updates.json",manifest,{flag:"wx"});
console.log(JSON.stringify({stage,manifest:h(manifest),updates}));