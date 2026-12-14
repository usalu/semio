import {writeFileSync,mkdirSync} from "node:fs";
import {createHash} from "node:crypto";
const g=import.meta.dir+"/🗑️generated";
const stage="house-ifc-archived-opening-host-authority-1419-delta";
const out=g+"/"+stage;
const h=b=>createHash("sha256").update(b).digest("hex");
async function exact(file,digest){const s=await Bun.file(g+"/"+file).text();if(h(s)!==digest)throw Error("unbound source "+file);return s;}
function replace(s,a,b){if(s.split(a).length!==2)throw Error("isolated splice "+a);return s.replace(a,()=>b);}
const rows=await Bun.file(g+"/bim-build-1413/inventory.json").json();
const updates=[];
mkdirSync(out+"/objects",{recursive:true});
function take(path,live,old,next){const digest=h(next);writeFileSync(out+"/objects/"+digest,next,{flag:"wx"});updates.push([path,live,old,digest]);}
async function edit(suffix,hash,fn){const [p,live,old]=rows.find(x=>x[0].endsWith(suffix));if(old!==hash)throw Error("preimage changed");const s=await exact("bim-build-1413/objects/"+old,old);take(p,live,old,fn(s));}
const CURVED_HASH="bb418c99bb53e841b0158415266c78a82aa5bc5ac8b2e94804258c864d914015";
await edit("🪟️straight-opening/🦀️.rs","24cb6f2734ff3c3f82c2d72a8d7da9db52a51f0da88445cf8d46ad9cb393a8d8",s=>{
 const start=s.indexOf("pub(super) enum CompletedOpening"),end=s.indexOf("pub(super) type CompletedOpenings",start);
 if(start<0||end<=start)throw Error("archive type missing");
 let section=s.slice(start,end);
 for(const [kind,type,v] of [["Door","IfcCompletedDoorFill","door"],["Window","IfcCompletedWindowFill","window"],["Void","IfcCompletedVoid","void"]]){
   section=replace(section,kind+"("+type+")",kind+"("+type+", usize)");
   const anchor="Self::"+kind+"("+v+")";
   if(section.split(anchor).length!==6)throw Error("receipt match layout "+kind);
   section=section.replaceAll(anchor,"Self::"+kind+"("+v+", _)");
 }
 section=replace(section,"impl CompletedOpening {",`impl CompletedOpening {
    pub(super) fn host_ordinal(&self) -> usize {
        match self { Self::Door(_, host) | Self::Window(_, host) | Self::Void(_, host) => *host }
    }
`);
 s=s.slice(0,start)+section+s.slice(end);
 s=replace(s,"IfcOpeningHost::StraightWall(_) => {\n                    let owner =", "IfcOpeningHost::StraightWall(host) => {\n                    let owner =");
 s=replace(s,"IfcOpeningHost::CurvedWall(_) => {\n                    let owner =", "IfcOpeningHost::CurvedWall(host) => {\n                    let owner =");
 for(const [kind,count] of [["Door",1],["Window",2],["Void",1]]){
   const anchor=".map(CompletedOpening::"+kind+")";
   if(s.split(anchor).length!==count+1)throw Error("archive constructor layout "+kind);
   s=s.replaceAll(anchor,".map(|receipt| CompletedOpening::"+kind+"(receipt, host))");
 }
 s=replace(s,"CompletedOpening::Window(_)", "CompletedOpening::Window(..)");
 s=replace(s,"CompletedOpening::Door(_)", "CompletedOpening::Door(..)");
 return s;
});
await edit("🌀️curved-opening/🦀️.rs", CURVED_HASH,s=>replace(s,"CompletedOpening::Window(_)","CompletedOpening::Window(..)"));
await edit("🦴️original-structural-analysis/🦀️.rs","ee2a83f7a8a6fc49f20253a8bcbf130f725ba94338974463b5b740656c8f7d9e",s=>{
 for(const [family,x] of [["Door","door"],["Window","window"],["Void","void"]])s=replace(s,"CompletedOpening::"+family+"("+x+")","CompletedOpening::"+family+"("+x+", _)");
 s=replace(s,"impl OriginalOpeningNewPhase{",`impl StagedExport {
    /// 🧭 Admits an authored New phase from the authenticated archived fill host.
    pub fn new_opening_phase_from_archive_issued(
        &self,read:&IfcSnapshotRead,revision:[u8;32],ordinal:usize,cx:&mut StepContext<'_>,
    )->Result<Option<OriginalOpeningNewPhase>,InferenceWorkFailure>{
        self.issued_model(read).map_err(|_|ValueError::invariant("opening phase snapshot changed"))?;
        let index=ordinal.checked_sub(1).ok_or_else(||ValueError::invariant("opening phase requires an archived fill"))?;
        let carrier=self.original_carrier.as_ref().ok_or_else(||ValueError::invariant("opening phase carrier missing"))?;
        let Some(receipt)=carrier.completed_openings.as_ref().and_then(|history|history.get(index)) else{return Ok(None);};
        if receipt.opening_index()!=ordinal||matches!(receipt,CompletedOpening::Void(..)){
            return Err(ValueError::invariant("opening phase archived fill changed").into());
        }
        let writer=carrier.bootstrap.as_ref().ok_or_else(||ValueError::invariant("opening phase writer retired"))?;
        if receipt.verify(writer,read,cx)?.is_none(){return Ok(None);}
        OriginalOpeningNewPhase::admit(read,revision,ordinal,receipt.host_ordinal(),cx)
    }
}
impl OriginalOpeningNewPhase{
    /// 🧱 Lends the archived wall ordinal of the phase proof.
    pub fn host_ordinal(&self)->usize{self.host}
`);
 return s;
});
const prior="house-paid-original-header-field-after-ifc2x3-product-1417-delta";
const [[p,live,,old]]=JSON.parse(await exact(prior+"/updates.json","6d5ec4f086c9c8eb8758da09cf2fb8213553549023f187a8c425833ace2a9d02"));
const src=await exact(prior+"/objects/"+old,old);
const start=src.indexOf("let mut previous_upper_window=wc_window_authoring;");
const end=src.indexOf("retire_sweep_states!(previous_upper_window,previous_upper_door,previous_living_door);",start);
if(start<0||end<=start)throw Error("upper series missing");
let section=src.slice(start,end);
section=replace(section,"Ok(OriginalOpeningNewPhase::admit(&read,revision,ordinal,host,cx))","Ok(held.original().unwrap().new_opening_phase_from_archive_issued(&read,revision,ordinal,cx))");
section=replace(section,"assert!(phase.is_some());","assert_eq!(phase.as_ref().map(OriginalOpeningNewPhase::host_ordinal),Some(host));");
take(p,live,old,src.slice(0,start)+section+src.slice(end));
const manifest=JSON.stringify(updates);
writeFileSync(out+"/updates.json",manifest,{flag:"wx"});
console.log(JSON.stringify({stage,manifest:h(manifest),updates}));