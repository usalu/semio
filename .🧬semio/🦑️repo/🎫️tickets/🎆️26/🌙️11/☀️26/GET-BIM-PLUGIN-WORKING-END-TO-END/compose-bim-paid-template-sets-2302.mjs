import {readFileSync as r,writeFileSync as w,mkdirSync as mk,existsSync as exists,rmSync as rm} from "node:fs";
const t=process.argv.at(-1),g=t+"/🗑️generated/",canonical="bim-canonical-2259.json",canonicalSha="b5d5eb1c671beebf21f0d1e115c8d35c4e53642df46a0d558458c764179f9faa";
const hash=x=>new Bun.CryptoHasher("sha256").update(x).digest("hex");
const donors=[["bim-paid-template-sets-and-wall-boolean-2302-delta","e72a50c2dc58ce925f64ea1e47d25c154e0e8a8d61069036a4ce2a438cef559d"]];
const locks=[["house-bim-reconciled-native-lock-edges-delta","10292d920f8be01838d38ad2c043b0e228c90db8ead419960b05c3ef75c29011"],["house-bim-native-managed-lock-settlement-verified-delta","26dd1ef0030c5f37f72460b7c9ddb8bf797cdab2daeda9341f9bbbcf94ebb4f6"]];
const inv=r(g+"bim-build-2259/inventory.json");if(hash(inv)!=="6f6c3d77d989ec4062bfd56d5f16e6ce90e7f9e7455ba5d090af641a8863969c")throw Error("inventory");
const initial=new Map(JSON.parse(inv).map(([p,l,h])=>[p,[l,h]])), updated=new Map(),donorObjects=new Map();
for(const [name,sha] of donors){
 const dir=g+name+"/",index=r(dir+"updates.json");if(hash(index)!==sha)throw Error(name);
 for(const [p,live,pre,post] of JSON.parse(index)){
  const [l,h]=initial.get(p)??[null,null], object=dir+"objects/"+post,bytes=r(object);
  const current=updated.get(p),currentHash=current?hash(current):h;
  if(l!==live||hash(bytes)!==post)throw Error("object proof "+name+" "+p);
  donorObjects.set(post,object);
  if(currentHash===pre){updated.set(p,bytes);continue;}
  if(!currentHash||!pre)throw Error("unexpected donor preimage "+name+" "+p);
  const old=donorObjects.get(pre)??["bim-build-2259","bim-build-2237","bim-build-2229","bim-build-2227","bim-build-2221","bim-build-2219","bim-build-2213","bim-build-2203","bim-build-2156","ifc2x3-paid-axis-cell-2203-delta","bim-wall-template-name-paid-integration-2213-delta","bim-editor-classification-schedule-2221-delta","bim-wall-extra-paid-holder-integration-2221-delta","ifc2x3-paid-unit-cells-2221-delta"].map(id=>g+id+"/objects/"+pre).find(exists);if(!old)throw Error("donor old object "+pre);
  const currentBytes=current??r(g+"bim-build-2259/objects/"+currentHash);
  if(hash(currentBytes)!==currentHash)throw Error("overlay preimage "+p);
  if(hash(r(old))!==pre)throw Error("base object "+p);
  const diff=Bun.spawnSync(["diff","-U","3",old,object]);
  if(diff.exitCode!==1)throw Error("diff "+p);
  const hunks=diff.stdout.toString().replace(/\n$/,"").split(/^@@[^\n]*\n/gm).slice(1);
  function apply(s,hunk){
   const lines=hunk.replace(/\n$/,"").split("\n");
   if(lines.some(x=>![" ","+","-"].includes(x[0])))throw Error("unsupported hunk "+name);
   const from=lines.filter(x=>x[0]!=="+").map(x=>x.slice(1)).join("\n");
   const to=lines.filter(x=>x[0]!=="-").map(x=>x.slice(1)).join("\n");
   const at=s.indexOf(from);
   if(at<0||s.indexOf(from,at+1)>=0)throw Error("overlap "+p+" "+from.slice(0,250));
   return s.slice(0,at)+to+s.slice(at+from.length);
  }
  if(!hunks.length||hash(hunks.reduce(apply,r(old,"utf8")))!==post)throw Error("restore "+p);
  try { updated.set(p,Buffer.from(hunks.reduce(apply,currentBytes.toString("utf8")))); }
  catch (error) {
   const tmp=mk(g+"merge-", {recursive:false});
   const file=g+"merge-/writer";
   try {
    w(file,currentBytes,{flag:"wx"});
    const merged=Bun.spawnSync(["diff3","-m",file,old,object]);
    if(merged.exitCode!==0) throw Error(name+" "+error.message+" "+merged.stderr.toString()+" "+merged.stdout.toString().split("\n").filter(l=>l.startsWith("<<<<<<<")).join(" "));
    updated.set(p,merged.stdout);
   } finally { rm(g+"merge-", {recursive:true,force:true}); }
  }
 }
}
const stage="bim-paid-template-sets-wall-boolean-composed-2302-delta",dir=g+stage+"/";mk(dir);mk(dir+"objects");
const updates=[...updated].map(([p,b])=>{const [l,h]=initial.get(p)??[null,null],post=hash(b);w(dir+"objects/"+post,b,{flag:"wx"});return[p,l,h,post];});
const index=JSON.stringify(updates)+"\n";w(dir+"updates.json",index,{flag:"wx"});const composed=[[stage,hash(index)]];
console.log(JSON.stringify({stage,manifest:hash(index),files:updates.length,verifiedDonors:donors.length}));
const result=Bun.spawnSync([process.execPath,t+"/verify-bim-source-extension-native-staging.mjs",canonical,canonicalSha,JSON.stringify([...composed,...locks])],{stdout:"inherit",stderr:"inherit"});
if(result.exitCode!==0)process.exit(result.exitCode??1);
const base=r(g+canonical);
if(hash(base)!==canonicalSha)throw Error("base canonical");
const o=JSON.parse(base),verification={...o.verification,receiptPrefix:canonical,paidTemplateSetsAndWallBooleanDonors:donors};
for(const [name,extra] of [["bim-canonical-2302.json",[]],["bim-canonical-locked-2302.json",locks]]){
 const data=JSON.stringify({...o,deltas:[...o.deltas,...composed,...extra],verification},null,2)+"\n";
 w(g+name,data,{flag:"wx"});console.log(name,hash(data));
 if(extra.length){const p=Bun.spawnSync([process.execPath,t+"/pack-bim-verified-build-stage.mjs",name,hash(data),"bim-build-2302","live-preimages-1158"],{stdout:"inherit",stderr:"inherit"});if(p.exitCode!==0)process.exit(p.exitCode??1);}
}
