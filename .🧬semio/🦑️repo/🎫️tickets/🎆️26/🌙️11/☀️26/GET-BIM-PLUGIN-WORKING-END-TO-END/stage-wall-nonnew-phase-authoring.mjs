import{readFile,writeFile,mkdir}from"node:fs/promises";import{join}from"node:path";import{createHash}from"node:crypto";
let g=join(import.meta.dir,"🗑️generated"),stage="house-paid-wall-nonnew-phase-authoring-delta",h=x=>createHash("sha256").update(x).digest("hex"),updates=[];
let defs=[
["house-paid-wall-override-skip-writer-delta","d2edc8ffdad69cec508d8ec5280f01963efbbdf7947e51199ebb756cae9caf6d"],
["house-paid-wall-override-skip-adapter-delta","ec0a0a448734d23e0f0ecb08593631b8d05961f6fb9eb7569778906e40069151"]
];
for(let[prior,old]of defs){let rows=JSON.parse(await readFile(join(g,prior,"updates.json"),"utf8"));let row=rows.find(x=>x[3]===old);if(!row)throw Error("path");let [path,live]=row;let s=await readFile(join(g,prior,"objects",old),"utf8");if(h(s)!==old)throw Error("old mismatch");function rep(a,b){if(s.split(a).length!==2)throw Error("anchor "+a);s=s.replace(a,b)}
 if(prior.includes("skip-writer")){
  rep("    nonce:u64,ordinal:usize,predecessor:u64,product:u64,\n    ids:[Option<u64>;4]","    nonce:u64,ordinal:usize,predecessor:u64,product:u64,phase:u8,\n    ids:[Option<u64>;4]");
  rep('0=>typed_text_value(entity,args,"Phase","IFCLABEL")==Some("Existing"),','0=>typed_text_value(entity,args,"Phase","IFCLABEL")==Some(match self.phase{0=>"Existing",1=>"Demolished",2=>"Temporary",_=>return Err(ValueError::invariant("wall authoring phase invalid").into())}),');
  rep('        if phase!="Existing"{return Err(ValueError::invariant("existing wall phase changed").into());}','        let phase_code=match phase{"Existing"=>0,"Demolished"=>1,"Temporary"=>2,_=>return Err(ValueError::invariant("non-New wall phase changed").into())};');
  rep("IfcExistingWallAuthoring{nonce,ordinal,predecessor,product:receipt.product,ids:[None;4]","IfcExistingWallAuthoring{nonce,ordinal,predecessor,product:receipt.product,phase:phase_code,ids:[None;4]");
  let anchor="(owner.nonce,owner.ordinal,owner.predecessor,owner.product)!=(nonce,ordinal,predecessor,receipt.product)";let at=s.indexOf(anchor,s.indexOf("pub fn existing_wall_authoring_step"));if(at<0)throw Error("phase tuple");s=s.slice(0,at)+s.slice(at).replace(anchor,"(owner.nonce,owner.ordinal,owner.predecessor,owner.product,owner.phase)!=(nonce,ordinal,predecessor,receipt.product,phase_code)");
 }else{
  rep('if label!="Existing"||!height.is_finite()||height<=1e-9','if !matches!(label,"Existing"|"Demolished"|"Temporary")||!height.is_finite()||height<=1e-9');
 }
 let next=h(s),out=join(g,stage);await mkdir(join(out,"objects"),{recursive:true});await writeFile(join(out,"objects",next),s);updates.push([path,live,old,next]);
}
let u=JSON.stringify(updates);await writeFile(join(g,stage,"updates.json"),u);console.log(JSON.stringify({stage,manifest:h(u),updates}));
