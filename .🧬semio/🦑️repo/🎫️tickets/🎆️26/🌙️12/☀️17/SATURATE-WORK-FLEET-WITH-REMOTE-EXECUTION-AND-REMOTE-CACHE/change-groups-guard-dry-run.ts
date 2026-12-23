import {readFileSync,readdirSync,statSync} from "node:fs";
import {join} from "node:path";
const O=process.argv[2]!,W="/Users/ueli/Documents/semio",m=join(O,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree");
const {missingHalvesV1}=await import(join(m,"🧩️missing-half/🟦️.ts"));
const {typescriptFactsV1}=await import(join(m,"🧩️missing-half/🔌️adapters/🟦️.ts"));
const {guardedPathV1,liveViewV1}=await import(join(m,"🧩️change-group/🛡️guard/🟦️.ts"));
const changed=new Set<string>(),since=Date.now()-12*3600e3;
for(const o of readdirSync("/Users/Shared/semio-store/v1/origins")){const d=`/Users/Shared/semio-store/v1/origins/${o}/segments`;let files:string[]=[];try{files=readdirSync(d);}catch{continue;}
 for(const f of files){if(statSync(join(d,f)).mtimeMs<since)continue;for(const l of readFileSync(join(d,f),"utf8").split("\n")){if(!l)continue;try{const e=JSON.parse(l);if(e.operation==="put"&&Number(e.hlc.split("-")[0])>since&&guardedPathV1(e.path))changed.add(e.path);}catch{}}}}
const view=liveViewV1(W),start=performance.now(),found:any[]=[];let worst=0;
for(const path of changed){const t=performance.now();found.push(...missingHalvesV1([path],view,typescriptFactsV1));worst=Math.max(worst,performance.now()-t);}
const importers=new Set(found.map(r=>r.importer));
console.log({changed:changed.size,held:importers.size,ms:Math.round(performance.now()-start),worst:Math.round(worst),kinds:Object.fromEntries(Object.entries(Object.groupBy(found,r=>r.kind)).map(([k,v])=>[k,v!.length]))});
for(const r of found.filter((_,i)=>i%Math.max(1,Math.floor(found.length/25))===0))console.log(r.kind,r.importer.replace(/[^ -~]+/g,"·"),"->",r.path.replace(/[^ -~]+/g,"·"),r.names.join());
