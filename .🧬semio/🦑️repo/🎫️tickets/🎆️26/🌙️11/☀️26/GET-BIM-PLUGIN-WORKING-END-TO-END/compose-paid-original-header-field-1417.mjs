import {writeFileSync,mkdirSync} from "node:fs";
import {createHash} from "node:crypto";
const g=import.meta.dir+"/🗑️generated";
const h=b=>createHash("sha256").update(b).digest("hex");
async function exact(p,d){const s=await Bun.file(g+"/"+p).text();if(h(s)!==d)throw Error("unbound source "+p);return s;}
function replace(s,a,b){if(s.split(a).length!==2)throw Error("splice "+a);return s.replace(a,()=>b);}
const donorStage="house-paid-original-header-field-fixture-1407-delta";
const parentStage="house-ifc2x3-fifth-curved-product-fixture-1406-delta";
const [[p,live,old,donorHash]]=JSON.parse(await exact(donorStage+"/updates.json","d14e052980d25fc5f390568b06f3aa66a22c6b69a5182ca920ed7c85093770bb"));
const [[target,targetLive,,previous]]=JSON.parse(await exact(parentStage+"/updates.json","0c1b35b95f9f488ee057127619bd013777864c48deb6409f52230ff6f8856ed2"));
if(p!==target||live!==targetLive)throw Error("unbound IFC root");
const donor=await exact(donorStage+"/objects/"+donorHash,donorHash);
const base=await exact("bim-build-1407/objects/"+old,old);
const current=await exact(parentStage+"/objects/"+previous,previous);
const moduleAnchor='#[path = "🧱️swept-owner/🦀️.rs"]';
const moduleText=donor.slice(donor.indexOf('#[path = "🧾️original-header/🦀️.rs"]'),donor.indexOf(moduleAnchor));
const fixtureAnchor="retire_sweep_states!(zone_receipts);";
const fixtureText=donor.slice(donor.indexOf("use super::{OriginalIfcHeaderField,OriginalIfcHeaderText};"),donor.indexOf(fixtureAnchor));
if(!moduleText||!fixtureText||replace(replace(base,moduleAnchor,moduleText+moduleAnchor),fixtureAnchor,fixtureText+fixtureAnchor)!==donor)throw Error("donor diverged outside two insertions");
const next=replace(replace(current,moduleAnchor,moduleText+moduleAnchor),fixtureAnchor,fixtureText+fixtureAnchor);
const digest=h(next),stage="house-paid-original-header-field-after-ifc2x3-product-1417-delta",out=g+"/"+stage;
mkdirSync(out+"/objects",{recursive:true});
writeFileSync(out+"/objects/"+digest,next,{flag:"wx"});
const manifest=JSON.stringify([[p,live,previous,digest]]);
writeFileSync(out+"/updates.json",manifest,{flag:"wx"});
console.log(JSON.stringify({stage,manifest:h(manifest),digest}));