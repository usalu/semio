/** 🧪️ Shows that the base lock of `overlay-keep.sh` leaves `repo stage test` creating and refreshing overlays: live's own `stageTestV1` on an invented checkout, stage and overlay base; only the building of the first copy and the test itself stand in. usage: bun overlay-keep-demo.ts */
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";

const build=join("/Users/ueli/Documents/semio","🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land");
const {stageTestV1,STAGE_RUN_PROTOCOL_V1}=await import(join(build,"🎭️stage-run/🟦️.ts")),{landHashV1,readLandPolicyV1}=await import(join(build,"🟦️.ts")),{landOverlayBaseLockedV1}=await import(join(build,"🏷️checkout/🟦️.ts"));
const root=mkdtempSync(join(tmpdir(),"keep-demo-")),live=join(root,"live"),stage=join(root,"stage"),base=join(root,"base"),lines:string[]=[];
const put=(at:string,path:string,text:string)=>{mkdirSync(dirname(join(at,path)),{recursive:true});writeFileSync(join(at,path),text);};
const alive=(pid:number)=>{try{process.kill(pid,0);return true;}catch{return false;}};
try{
 put(live,"🧰️framework/m/🟦️.ts","export const v=1;\n");put(live,"✏️s/c/Cargo.toml","[package]\n");put(live,"MODULE.bazel","\n");mkdirSync(join(live,".cache"),{recursive:true});
 put(stage,"tree/🧰️framework/m/🟦️.ts","export const v=2;\n");put(stage,"tree/✏️s/c/new.txt","staged\n");
 writeFileSync(join(stage,"stage.json"),JSON.stringify({version:1,id:"stage",lane:"T1",title:"t",bases:{"🧰️framework/m/🟦️.ts":landHashV1(Buffer.from("export const v=1;\n")),"✏️s/c/new.txt":null},deletes:[]}));
 put(base,"hand-edits-keep.lock/pid",String(process.pid));
 console.log("marked, live's function says base locked =",landOverlayBaseLockedV1(base,alive));
 const request={root:live,directory:stage,files:["🧰️framework/m/🟦️.ts"],language:"en",environment:{},notice:(line:string)=>lines.push(line)};
 const ports={rule:{...STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:512},journal:null,overlayBase:base,policy:readLandPolicyV1(),build:async(_:string,overlay:string)=>{put(overlay,"🧰️framework/m/🟦️.ts","export const v=2;\n");mkdirSync(join(overlay,"✏️s"),{recursive:true});writeFileSync(join(overlay,".land-overlay"),"1\n");},tests:async()=>({passed:true,lines:["ok"]})};
 const started=Date.now(),first=await stageTestV1(request,ports);
 console.log("create:",first.status,"overlay exists =",existsSync(first.overlay),`${Date.now()-started} ms`);
 put(live,"✏️s/c/Cargo.toml","[package]\nname=1\n");
 const again=Date.now(),second=await stageTestV1(request,ports);
 console.log("refresh:",second.status,"same overlay =",second.overlay===first.overlay,"took live's change =",readFileSync(join(second.overlay,"✏️s/c/Cargo.toml"),"utf8").includes("name=1"),`${Date.now()-again} ms`);
 console.log("mode lines:",lines.filter(line=>/overlay|refreshed|cold|warm/i.test(line)).map(line=>line.split(root).join("<invented>").slice(0,120)));
 console.log("mark still there =",existsSync(join(base,"hand-edits-keep.lock/pid")),"locked =",landOverlayBaseLockedV1(base,alive),"base holds",readdirSync(base).sort().join(" "));
}finally{rmSync(root,{recursive:true,force:true});}
