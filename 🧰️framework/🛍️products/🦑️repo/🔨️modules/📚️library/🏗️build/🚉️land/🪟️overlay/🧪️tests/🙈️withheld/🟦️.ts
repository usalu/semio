import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {appendFileSync,existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,symlinkSync,truncateSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {landLinkWorkspaceV1,landProvideWithheldV1,landWithholdV1} from "../../🟦️.ts";
import {readLandPolicyV1,type LandPolicyV1} from "../../../🟦️.ts";
import {createFleetRegistryV1,ensureFleetIdentityV1,fleetRegistrationPathV1,syncFleetIdentityV1} from "../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";

const policy=readLandPolicyV1(),paths=policy.overlay.withheld.map(row=>row.path);
const put=(root:string,path:string,text:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
const scratch=(body:(live:string,overlay:string)=>Promise<void>)=>async()=>{
 const directory=mkdtempSync(join(tmpdir(),"withheld-")),live=join(directory,"live"),overlay=join(directory,"overlay");
 try{
  mkdirSync(overlay,{recursive:true});
  put(live,".cache/f/identity/origin.key","private\n");put(live,".cache/f/identity/cache-read.key","token\n");
  put(live,".cache/f/runs/20260101T000000000Z-1-abc/record.json","{}\n");put(live,".cache/f/runs/latest.json","{}\n");
  put(live,".cache/f/claims/one.json","{}\n");
  await body(live,overlay);
 }finally{rmSync(directory,{recursive:true,force:true});}
};
const limits=(rows:LandPolicyV1["overlay"]["withheld"]=policy.overlay.withheld):LandPolicyV1=>({...policy,overlay:{...policy.overlay,links:[".cache"],rootFiles:[],rustRoots:[],inputs:[],roots:[],withheld:rows}});
const bind=(live:string,overlay:string,held=limits())=>landLinkWorkspaceV1(live,overlay,undefined,undefined,held);
const seen=(live:string,overlay:string):{live:Record<string,string>;ways:string[]}=>{const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️compare.py"),live,overlay,...paths],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout);};
/** ✍️ Every way of changing a place, tried from inside the overlay. */
const attack=(overlay:string):void=>{
 for(const file of [".cache/f/identity/origin.key",".cache/f/runs/latest.json",".cache/f/runs/20260101T000000000Z-1-abc/record.json"]){
  const path=join(overlay,file);mkdirSync(dirname(path),{recursive:true});
  writeFileSync(path,"written");appendFileSync(path,"appended");truncateSync(path,1);rmSync(path);writeFileSync(path,"created");
 }
 put(overlay,".cache/f/identity/beside.key","new");put(overlay,".cache/f/runs/beside/record.json","new");
};

test("an overlay holds neither the identity nor the run records of the live checkout, and nothing done in it changes them",scratch(async(live,overlay)=>{
 const before=seen(live,overlay).live;
 await bind(live,overlay);
 expect([existsSync(join(overlay,".cache/f/identity/origin.key")),existsSync(join(overlay,".cache/f/runs")),existsSync(join(overlay,".cache/f/claims/one.json"))]).toEqual([false,false,true]);
 attack(overlay);
 expect(seen(live,overlay)).toEqual({live:before,ways:[]});
}));

test("an overlay bound before the paths were withheld loses its links at the next binding, without the live files being touched",scratch(async(live,overlay)=>{
 const before=seen(live,overlay).live;
 await bind(live,overlay,limits([]));
 expect(seen(live,overlay).ways.length).toBeGreaterThan(0);
 await bind(live,overlay);
 expect(seen(live,overlay)).toEqual({live:before,ways:[]});
}));

test("a linked folder above a withheld path is refused instead of removed through",scratch(async(live,overlay)=>{
 const before=seen(live,overlay).live;
 symlinkSync(join(live,".cache"),join(overlay,".cache"),"junction");
 expect(()=>landWithholdV1(overlay,paths)).toThrow(/cannot be withheld/u);
 expect(seen(live,overlay).live).toEqual(before);
}));

test("a run that names a test needing a withheld path gets a clone of it, and writing the clone leaves the live files",scratch(async(live,overlay)=>{
 const rows=policy.overlay.withheld.map(row=>row.path===".cache/f/runs"?{...row,neededBy:["a/🧪️tests/🟦️.ts"]}:row),before=seen(live,overlay).live;
 await bind(live,overlay,limits(rows));
 landProvideWithheldV1(live,overlay,["b/🧪️tests/🟦️.ts"],limits(rows));
 expect(existsSync(join(overlay,".cache/f/runs"))).toBe(false);
 landProvideWithheldV1(live,overlay,["a/🧪️tests/🟦️.ts"],limits(rows));
 expect(readFileSync(join(overlay,".cache/f/runs/latest.json"),"utf8")).toBe("{}\n");
 expect(existsSync(join(overlay,".cache/f/identity/origin.key"))).toBe(false);
 attack(overlay);
 expect(seen(live,overlay).live).toEqual(before);
}));

test("a root that is an overlay never makes or publishes an identity, although it names a machine and a store",scratch(async(live,overlay)=>{
 const store=join(dirname(live),"store");
 put(overlay,".cache/f/machine.json",JSON.stringify({originId:"g1-m01",groupId:"g1",storeRoot:store}));
 put(overlay,".land-overlay","");
 const answer=await syncFleetIdentityV1({root:overlay});
 expect([answer.published,answer.registration,existsSync(store),existsSync(join(overlay,".cache/f/identity/origin.key"))]).toEqual([false,undefined,false,false]);
 expect(answer.error).toContain("overlay");
}));

const identity=policy.overlay.withheld.find(row=>row.path===".cache/f/identity")!;

test("every file name the code puts below identity, and every one this checkout holds there, is public or secret",()=>{
 let checkout=import.meta.dir;while(!existsSync(join(checkout,"MODULE.bazel"))&&dirname(checkout)!==checkout)checkout=dirname(checkout);
 const names=new Set(["origin.key","registration.json",...["admin","cache-read","cache-write","submit","worker"].map(role=>role+".key")]),literal=/(?:"f",\s*"identity",\s*|fleetIdentityDirectoryV1\([A-Za-z.]+\),\s*)"([^"]+)"/gu;
 const walk=(folder:string):void=>{for(const entry of readdirSync(folder,{withFileTypes:true})){const path=join(folder,entry.name);if(entry.isDirectory()){if(!["node_modules","target","🎯️target","🧪️tests","🧫️fixtures","🗑️generated","🤖️generated","dist",".cache"].includes(entry.name))walk(path);}else if(/\.(?:ts|mjs|rs)$/u.test(entry.name))for(const match of readFileSync(path,"utf8").matchAll(literal))names.add(match[1]!);}};
 walk(join(checkout,"🧰️framework"));
 try{for(const name of readdirSync(join(checkout,".cache/f/identity")))names.add(name);}catch{}
 const patterns=[...identity.public,...identity.secret].map(pattern=>new RegExp(pattern,"u"));
 expect([...names].filter(name=>!patterns.some(pattern=>pattern.test(name)))).toEqual([]);
},120000);

/** 🏬️ A store with one origin, pinned on the live tree by the live tree's own first look. */
const pinnedStore=async(live:string):Promise<Readonly<{store:string;pins:string}>>=>{
 const store=join(dirname(live),"store"),maker=join(dirname(live),"maker"),pins=join(live,".cache/f/identity/pins-green.json");
 const {registration}=await ensureFleetIdentityV1({root:maker,originId:"g1-m01",group:"g1"});
 put(dirname(fleetRegistrationPathV1(store,"g1-m01")),"fleet-auth.json",JSON.stringify(registration));
 const registry=createFleetRegistryV1({storeRoot:store,group:"g1",pinsPath:pins});await registry.refresh(true);
 expect(registry.status("g1-m01").status).toBe("ok");
 return {store,pins};
};
const changeKey=async(live:string,store:string):Promise<void>=>{
 const other=join(dirname(live),"other"),{registration}=await ensureFleetIdentityV1({root:other,originId:"g1-m01",group:"g1"});
 writeFileSync(fleetRegistrationPathV1(store,"g1-m01"),JSON.stringify(registration));
};
const judged=async(root:string,store:string):Promise<string>=>{const registry=createFleetRegistryV1({storeRoot:store,group:"g1",pinsPath:join(root,".cache/f/identity/pins-green.json")});await registry.refresh(true);return registry.status("g1-m01").status+(registry.keys().status==="ok"?"":" "+String((registry.keys() as {reason?:string}).reason));};

test("a changed origin key is refused from an overlay as from the live tree",scratch(async(live,overlay)=>{
 const {store}=await pinnedStore(live);
 await bind(live,overlay);put(overlay,".land-overlay","");
 expect(await judged(overlay,store)).toBe("ok");
 await changeKey(live,store);
 expect([await judged(live,store),await judged(overlay,store)]).toEqual(["conflict","conflict"]);
}));

test("under an overlay a missing or unreadable pins file is a refusal with its path, outside it stays a first look",scratch(async(live,overlay)=>{
 const {store,pins}=await pinnedStore(live);
 put(overlay,".land-overlay","");
 const file=join(overlay,".cache/f/identity/pins-green.json");
 for(const state of ["missing","unreadable"]){
  if(state==="unreadable")put(overlay,".cache/f/identity/pins-green.json","{");
  const answer=await judged(overlay,store);
  expect(answer.startsWith("pending ")&&answer.includes(file)&&answer.includes("first sight")&&answer.includes("ersten Sehen")).toBe(true);
 }
 rmSync(pins);
 expect(await judged(live,store)).toBe("ok");
}));

test("a key pinned from an overlay stays there and leaves the live tree byte for byte the same",scratch(async(live,overlay)=>{
 const {store}=await pinnedStore(live),before=seen(live,overlay).live;
 await bind(live,overlay);put(overlay,".land-overlay","");
 const {registration}=await ensureFleetIdentityV1({root:join(dirname(live),"second"),originId:"g1-m02",group:"g1"});
 put(dirname(fleetRegistrationPathV1(store,"g1-m02")),"fleet-auth.json",JSON.stringify(registration));
 expect(await judged(overlay,store)).toBe("ok");
 expect(readFileSync(join(overlay,".cache/f/identity/pins-green.json"),"utf8")).toContain("g1-m02");
 expect(seen(live,overlay).live).toEqual(before);
}));
