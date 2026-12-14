import {writeFileSync,mkdirSync} from "node:fs";
import {createHash} from "node:crypto";
const g=import.meta.dir+"/🗑️generated";
const stage="house-paid-living-window-and-door-source-1402-delta";
const h=b=>createHash("sha256").update(b).digest("hex");
async function entries(stage,digest){
 const m=await Bun.file(g+"/"+stage+"/updates.json").text();
 if(h(m)!==digest)throw Error("manifest changed "+stage);
 return JSON.parse(m);
}
async function source(stage,digest){
 const s=await Bun.file(g+"/"+stage+"/objects/"+digest).text();
 if(h(s)!==digest)throw Error("source changed "+stage);
 return s;
}
function replace(source,old,next){
 if(source.split(old).length!==2)throw Error("conflicting splice");
 return source.replace(old,()=>next);
}
function section(source,first,last){
 const a=source.indexOf(first);
 const b=last?source.indexOf(last,a+first.length):source.length;
 if(a<0||b<=a||source.indexOf(first,a+1)>=0)throw Error("unbound source section");
 return source.slice(a,b);
}
const current="house-paid-new-window-subset-and-void-1401-delta";
const base="bim-build-1358";
const dir=g+"/"+stage;
mkdirSync(dir+"/objects",{recursive:true});
const updates=[];
function add(path,live,old,next){
 const d=h(next);
 writeFileSync(dir+"/objects/"+d,next,{flag:"wx"});
 updates.push([path,live,old,d]);
}
const currentRows=await entries(current,"713140d002635add56750f753761db6a5416b84775c31928e7569ba7bfd39023");
for(const [n,pin,first,last] of [
 ["house-paid-new-door-flip-writer-1358-delta","dccf473bac20c5d78ce6ade45e64346130a8ddd56a877c999a2e51f8efe7cf18","pub trait IfcNewDoorAuthoringSource",null],
 ["house-paid-new-door-flip-source-1358-delta","092e24a6e30e0b96116d9f324894732eac0870ae2cc09e46efc6e3bc0c6b32a8","impl IfcNewDoorAuthoringSource<ModelSnapshot>","impl StagedExport{"],
]){
 const [[path,live,baseHash,donorHash]]=await entries(n,pin);
 const row=currentRows.find(x=>x[0]===path&&x[1]===live&&x[2]===baseHash);
 const baseText=await source(base,baseHash);
 const donor=await source(n,donorHash);
 const old=section(baseText,first,last), next=section(donor,first,last);
 if(replace(baseText,old,next)!==donor)throw Error("donor diverged outside splice");
 let combined=replace(await source(current,row[3]),old,next);
 if(last)combined=replace(combined,"window authoring requires right-handed occurrence","window authoring requires unflipped occurrence");
 add(path,live,row[3],combined);
}
const root="house-ifc2x3-fifth-curved-inner-trim-fixture-1358-delta";
const [[p,live,,previous]]=await entries(root,"9a5c78edfff6f51272e14771b58e40d6bba36c50262b8f4b5d89c3791dde95cd");
const original=await source(root,previous);
let loop=section(original,"let mut previous_later_window=None;","retire_sweep_states!(previous_later_window);");
loop=replace(loop,`let mut previous_later_window=None;
for (ordinal,host,first) in [(12,19,5271),(13,14,5274),(14,15,5277)]{`,`let mut living_window_authoring = {
    let (ordinal,host,first) = (16,16,5280);`);
loop=replace(loop,`        let previous=if ordinal==12{IfcNewWindowAuthoringPredecessor::Door(entry_door_authoring.as_ref().unwrap())}else{IfcNewWindowAuthoringPredecessor::New(previous_later_window.as_ref().unwrap())};`,`        let previous=IfcNewWindowAuthoringPredecessor::New(previous_later_window.as_ref().unwrap());`);
loop=replace(loop,`    retire_sweep_states!(previous_later_window,thermal,phase);
    previous_later_window=next;
}`,`    retire_sweep_states!(thermal,phase);
    next
};`);
loop=loop.replaceAll("later ground window","living window");
loop=replace(loop,"&fill_containment[ordinal]","&fill_containment[ordinal-1]");
const anchor="retire_sweep_states!(previous_later_window);";
add(p,live,previous,replace(original,anchor,loop+"retire_sweep_states!(living_window_authoring);\n"+anchor));
const m=JSON.stringify(updates);
writeFileSync(dir+"/updates.json",m,{flag:"wx"});
console.log(JSON.stringify({stage,manifest:h(m),updates}));