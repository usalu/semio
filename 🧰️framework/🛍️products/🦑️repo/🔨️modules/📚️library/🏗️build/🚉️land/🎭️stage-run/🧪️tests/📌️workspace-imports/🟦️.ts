import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {withStageOverlayV1} from "../../🟦️.ts";
import {landBindOverlayV1,landMemberLinksV1,landTouchedMemberLinkV1} from "../../../🪟️overlay/🟦️.ts";
import {readLandPolicyV1,landHashV1} from "../../../🟦️.ts";
import {ports,put,request,still} from "../../🎰️pool/🧪️tests/🎬️scene.ts";

const link=(live:string,at:string,to:string)=>{mkdirSync(dirname(join(live,at)),{recursive:true});symlinkSync(join(live,to),join(live,at),"junction");};
const PACKAGES={"@scope/ui":"🧰️framework/ui","@scope/plug":"✏️s/plug","@scope/gone":"✏️s/gone","@scope/hub":"🌎️hub/pkg"};
const scene=(directory:string)=>{
 const live=join(directory,"live"),stage=join(directory,"stage");
 for(const [name,folder] of Object.entries(PACKAGES)){put(live,folder+"/package.json",JSON.stringify({name,type:"module",main:"index.js"}));put(live,folder+"/index.js",'export default "live";\n');}
 for(const at of ["node_modules","✏️s/node_modules","🌎️hub/node_modules","🏢️app/node_modules"])for(const [name,folder] of Object.entries(PACKAGES))link(live,at+"/"+name,folder);
 put(live,".cache/registry/external/index.js",'export default "registry";\n');put(live,".cache/registry/external/package.json",'{"type":"module","main":"index.js"}');link(live,"node_modules/external",".cache/registry/external");
 put(live,"✏️s/plug/member.txt","x");link(live,"✏️s/plug/node_modules/external",".cache/registry/external");
 put(live,"🏢️app/package.json","{}");put(live,"✏️s/package.json","{}");put(live,"🌎️hub/package.json","{}");
 const writes={"🧰️framework/ui/index.js":'export default "staged";\n',"✏️s/plug/index.js":'export default "staged";\n',"🌎️hub/pkg/index.js":'export default "staged";\n',"🏢️app/x.ts":"export {};\n"},deletes=["✏️s/gone/index.js","✏️s/gone/package.json"],bases:Record<string,string|null>={};
 for(const path of [...Object.keys(writes),...deletes])bases[path]=path==="🏢️app/x.ts"?null:landHashV1(Buffer.from(path.endsWith("package.json")?JSON.stringify({name:"@scope/gone",type:"module",main:"index.js"}):'export default "live";\n'));
 for(const [path,text] of Object.entries(writes))put(stage,"tree/"+path,text);
 writeFileSync(join(stage,"stage.json"),JSON.stringify({version:1,id:"imports",lane:"agent",title:"imports",bases,deletes}));
 return {live,stage};
};
const imported=(overlay:string,from:string,name:string):string=>{
 put(overlay,from+"/probe.mjs",`import(${JSON.stringify(name)}).then(value=>console.log(value.default),()=>console.log("absent"));\n`);
 return spawnSync(process.execPath,[join(overlay,from,"probe.mjs")],{cwd:join(overlay,from),encoding:"utf8"}).stdout.trim();
};

test("a package imported by name in the overlay is the staged one, or absent when the stage deletes it, from the root and from every top folder, cold, warm and after a package was added live, and registry packages stay shared",async()=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"stage-imports-")));
 try{
  const {live,stage}=scene(directory),base=readLandPolicyV1(),policy={...base,overlay:{...base.overlay,roots:["🧰️framework"],links:["node_modules","✏️s",".🧬semio"],rustRoots:["✏️s"],inputs:[],rootFiles:[]}} as typeof base;
  const {build:_,...real}=ports(directory,1,{journal:still as never,policy});
  for(const round of ["cold","warm"])await withStageOverlayV1(request(live,stage),real,async overlay=>{
   const seen:string[]=[];
   for(const from of [".","🧰️framework","✏️s","🌎️hub","🏢️app"])for(const name of Object.keys(PACKAGES))seen.push(round+" "+from+" "+name+" "+imported(overlay,from,name));
   expect(seen).toEqual(seen.map(row=>row.replace(/[^ ]+$/u,row.includes("@scope/gone")?"absent":"staged")));
   expect(realpathSync(join(overlay,"node_modules/external"))).toBe(join(live,".cache/registry/external"));
   expect(imported(overlay,"✏️s/plug","external")).toBe("registry");
  });
  put(live,"✏️s/late/package.json",JSON.stringify({name:"@scope/late",type:"module",main:"index.js"}));put(live,"✏️s/late/index.js",'export default "late";\n');link(live,"node_modules/@scope/late","✏️s/late");
  await withStageOverlayV1(request(live,stage),real,async overlay=>{
   expect(realpathSync(join(overlay,"node_modules/@scope/late"))).toBe(realpathSync(join(overlay,"✏️s/late")));
   expect(imported(overlay,"🏢️app","@scope/plug")).toBe("staged");
  });
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a package the stage adds is linked nowhere, so importing it by name fails in the overlay as it failed before",async()=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"stage-added-")));
 try{
  const {live,stage}=scene(directory),base=readLandPolicyV1(),policy={...base,overlay:{...base.overlay,roots:["🧰️framework"],links:["node_modules","✏️s",".🧬semio"],rustRoots:["✏️s"],inputs:[],rootFiles:[]}} as typeof base;
  const manifest=JSON.parse(readFileSync(join(stage,"stage.json"),"utf8"));
  for(const [path,text] of [["🧰️framework/new/package.json",JSON.stringify({name:"@scope/new",type:"module",main:"index.js"})],["🧰️framework/new/index.js",'export default "staged";\n']] as const){put(stage,"tree/"+path,text);manifest.bases[path]=null;}
  writeFileSync(join(stage,"stage.json"),JSON.stringify(manifest));
  const {build:_,...real}=ports(directory,1,{journal:still as never,policy});
  await withStageOverlayV1(request(live,stage),real,async overlay=>{
   expect(readFileSync(join(overlay,"🧰️framework/new/index.js"),"utf8")).toContain("staged");
   for(const from of [".","🧰️framework","✏️s"])expect(imported(overlay,from,"@scope/new")).toBe("absent");
  });
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a workspace link in the node_modules of a member folder refuses a stage that changes its package or one that package depends on, and is one line for every other stage",()=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"stage-member-")));
 try{
  const live=join(directory,"live"),overlay=join(directory,"overlay"),policy=readLandPolicyV1(),lines:string[]=[];
  put(live,"🧰️framework/ui/package.json",JSON.stringify({name:"@scope/ui",dependencies:{"@scope/base":"workspace:*",external:"1"}}));put(live,"🧰️framework/base/package.json",JSON.stringify({name:"@scope/base",peerDependencies:{"@scope/ui":"workspace:*"}}));
  put(live,"🧰️framework/other/index.js","o");put(live,".cache/registry/external/index.js","r");mkdirSync(join(overlay,"🧰️framework"),{recursive:true});
  link(live,".cache/store/g/node_modules/@scope/base","🧰️framework/base");link(live,".cache/store/g/w/0/node_modules/external",".cache/registry/external");
  symlinkSync(join(live,".cache/store/g/node_modules"),join(live,"node_modules"),"junction");
  const bind=(paths:readonly string[])=>landBindOverlayV1(live,overlay,policy,new Set(["🧰️framework"]),undefined,undefined,new Set(),()=>{},{paths,notice:(count,at,name)=>{lines.push(count+" "+at+" "+name);}});
  expect(landMemberLinksV1(live,policy)).toEqual([]);bind(["🧰️framework/base/index.js"]);expect(lines).toEqual([]);
  link(live,".cache/store/g/w/1/node_modules/@scope/ui","🧰️framework/ui");
  expect(landMemberLinksV1(live,policy)).toEqual([{link:".cache/store/g/w/1/node_modules/@scope/ui",name:"@scope/ui",folder:"🧰️framework/ui"}]);
  bind(["🧰️framework/other/index.js","🧰️framework/ui-kit/x.ts"]);
  expect(lines).toEqual(["1 .cache/store/g/w/1/node_modules/@scope/ui @scope/ui"]);
  for(const path of ["🧰️framework/ui/index.js","🧰️framework/base/deleted.ts"])expect(()=>bind([path])).toThrow("overlay.member-link");
  expect(landTouchedMemberLinkV1(live,landMemberLinksV1(live,policy),["🧰️framework/base/deleted.ts"],policy)).toEqual({link:".cache/store/g/w/1/node_modules/@scope/ui",name:"@scope/ui",path:"🧰️framework/base/deleted.ts"});
 }finally{rmSync(directory,{recursive:true,force:true});}
});
