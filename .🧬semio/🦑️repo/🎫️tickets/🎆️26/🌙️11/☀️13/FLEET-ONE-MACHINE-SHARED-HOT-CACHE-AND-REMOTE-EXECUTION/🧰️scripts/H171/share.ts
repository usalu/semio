import {readFileSync,readdirSync,statSync,writeFileSync} from "node:fs";
import {join} from "node:path";
const root="/Users/ueli/Documents/semio",G=process.argv[2]!;
const live=await import(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔭️interface/🟦️.ts"));
const staged=await import(join(G,"🧰️scripts/H171/proof/iface/🟦️.ts"));
const files:string[]=[];
const walk=(dir:string,depth:number)=>{if(files.length>2500||depth>14)return;let names:string[];try{names=readdirSync(dir);}catch{return;}for(const name of names){if(name==="node_modules"||name==="dist"||name==="target"||name.startsWith(".")||name==="🧪️tests"||name==="🧪️test")continue;const path=join(dir,name);let stat;try{stat=statSync(path);}catch{continue;}if(stat.isDirectory())walk(path,depth+1);else if(name.endsWith(".rs")&&stat.size>400&&stat.size<400000)files.push(path);}};
walk(join(root,"🧰️framework"),0);
let total=0,maskedLive=0,maskedStaged=0,voidLive=0,voidStaged=0;
for(const path of files){
 const text=readFileSync(path,"utf8");total+=text.length;
 const a=live.maskRustSourceV1(text),b=staged.maskRustSourceV1(text);
 if(a.void)voidLive+=text.length;else maskedLive+=text.length-a.masked.length;
 if(b.void)voidStaged+=text.length;else maskedStaged+=text.length-b.masked.length;
}
console.log(JSON.stringify({files:files.length,totalBytes:total,maskedLiveBytes:maskedLive,maskedStagedBytes:maskedStaged,shareLive:+(maskedLive/total).toFixed(3),shareStaged:+(maskedStaged/total).toFixed(3),voidLive,voidStaged}));
