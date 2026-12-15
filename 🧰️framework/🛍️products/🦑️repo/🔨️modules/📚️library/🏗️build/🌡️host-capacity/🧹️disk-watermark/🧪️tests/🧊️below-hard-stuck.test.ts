import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import Ajv from "ajv";
import cases from "./🧫️fixtures/🧊️below-hard-stuck.json";
import schema from "./🧬️schema/🧊️below-hard-stuck.json";
import {createDiskWatermarkV1,diskHostFutileUntilV1} from "../🎛️controller/🟦️.ts";
import {DISK_WATERMARK_POLICY_V1,awaitDiskWatermarkV1,formatDiskWatermarkStatusV1,isDiskWatermarkStateV1,type DiskWatermarkStateV1} from "../🟦️.ts";

const G=1024**3,policy={...DISK_WATERMARK_POLICY_V1,reclaimMode:"enforce" as const,floor:{...DISK_WATERMARK_POLICY_V1.floor,compactBeforeEvict:false}};

test("a futile pass below the hard mark backs off while nothing the product may remove changed, with an independent oracle",()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);
 const oracle=spawnSync("python3",["-I","-c",`import json,sys\nr=json.load(sys.stdin)\nprint(json.dumps([x["ended"]+(min(300000,15000*2**min(10,x["passes"]-1)) if x["free"]>=x["baseline"] and (x["free"]>=x["hard"] or x["bound"] or x["quiet"]) and not x["inode"] and x["pending"]==0 else 15000) for x in r]))`],{input:JSON.stringify(cases),encoding:"utf8"});
 expect(oracle.status).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual(cases.map(row=>row.until));
 expect(cases.map(row=>diskHostFutileUntilV1(row,15000,300000))).toEqual(cases.map(row=>row.until));
});

const worker=(state:{free:number;collectable:string|undefined;pending?:number;images?:boolean})=>{
 let at=0,starts=0,published:DiskWatermarkStateV1|undefined;
 const controller=createDiskWatermarkV1({policy,platform:"darwin",pid:1,role:()=>"worker",facts:()=>({partition:"/",totalBytes:228*G,freeBytes:state.free}),collectable:()=>state.collectable,images:()=>state.images===false?[]:[{id:"rust",capacityBytes:72*G,freeBytes:50*G,allocatedBytes:57*G},{id:"products",capacityBytes:8*G,freeBytes:6*G,allocatedBytes:2*G}],now:()=>at,override:()=>({source:"default"}),lease:()=>()=>undefined,write:()=>{},publish:value=>{published=value;},run:async request=>{if(request.scope==="host")starts++;return{exitCode:0};}});
 const tick=async()=>{controller.tick("enforce");await new Promise<void>(resolve=>setImmediate(resolve));};
 return{controller,tick,starts:()=>starts,at:(value:number)=>{at=value;},published:()=>published,state};
};

test("a worker below the hard mark with nothing new to collect doubles its pause up to five minutes; a new item, a fall and a request restart it at fifteen seconds",async()=>{
 const run=worker({free:7*G,collectable:"a"});
 for(let at=0;at<=600000;at+=1000){run.at(at);await run.tick();}
 expect(run.starts()).toBeLessThanOrEqual(8);
 const before=run.starts();
 run.state.collectable="b";run.at(601000);await run.tick();run.at(616000);await run.tick();
 expect(run.starts()).toBeGreaterThanOrEqual(before+1);
 await run.controller.stop();
 const unknown=worker({free:7*G,collectable:undefined});
 for(let at=0;at<=300000;at+=1000){unknown.at(at);await unknown.tick();}
 expect(unknown.starts()).toBeGreaterThanOrEqual(15);
 await unknown.controller.stop();
 const falling=worker({free:7*G,collectable:"a"});
 for(let at=0;at<=300000;at+=1000){falling.at(at);falling.state.free=Math.max(1,7*G-at*21000);await falling.tick();}
 expect(falling.starts()).toBeGreaterThanOrEqual(15);
 await falling.controller.stop();
});

test("the state names the stuck reason and the one thing that helps: the build images, their allocated bytes",async()=>{
 const run=worker({free:7*G,collectable:"a"});
 run.at(0);await run.tick();run.at(1);await run.tick();
 const state=run.published()!;
 expect(isDiskWatermarkStateV1(state)).toBe(true);
 expect(state.stuck).toMatchObject({level:"hard",passes:1,help:{kind:"build-images",bytes:59*G}});
 const english=formatDiskWatermarkStatusV1("en",state,1).join("\n"),german=formatDiskWatermarkStatusV1("de",state,1).join("\n");
 expect(english).toContain("build images");expect(english).toContain("59 GiB");expect(english).toContain("decision");
 expect(german).toContain("Build-Images");expect(german).toContain("59 GiB");expect(german).toContain("Entscheidung");
 run.state.collectable="b";run.at(2);await run.tick();
 expect(run.published()!.stuck).toBeUndefined();
 await run.controller.stop();
 const none=worker({free:7*G,collectable:"a",images:false});
 none.at(0);await none.tick();none.at(1);await none.tick();
 expect(none.published()!.stuck).toMatchObject({level:"hard"});
 expect(none.published()!.stuck!.help).toBeUndefined();
 await none.controller.stop();
});

test("a heavy build on a stuck machine is refused at once with the reason, a soft machine with room is not, and a machine that is not stuck waits as before",async()=>{
 const stuck={level:"hard" as const,sinceMs:0,passes:3,nextMs:90000,help:{kind:"build-images" as const,bytes:59*G}};
 const base={version:1 as const,atMs:0,pid:1,mode:"enforce" as const,enabled:true,platform:"darwin",source:"default" as const,level:"hard" as const,gc:{state:"cooling" as const,level:"hard" as const,scope:"host" as const,nextMs:90000},counters:{started:3,escalated:0,cancelled:0,failed:0,futile:3}};
 const marks={softBytes:25*G,hardBytes:13.5*G,hysteresisBytes:4.5*G,targetBytes:30*G};
 const wait=(free:number,state:DiskWatermarkStateV1|null,need=4*G)=>{let at=0;return awaitDiskWatermarkV1({facts:()=>({partition:"/",totalBytes:228*G,freeBytes:free}),marks:()=>marks,state:()=>state,needBytes:need,now:()=>at,sleep:async()=>{at+=1000000;},language:"en"});};
 expect(await wait(7*G,{...base,stuck})).toMatchObject({outcome:"refused",reason:"stuck"});
 expect(await wait(22.5*G,{...base,level:"soft",stuck:{...stuck,level:"soft"}})).toMatchObject({outcome:"clear"});
 expect(await wait(7*G,base)).toMatchObject({outcome:"gave-up",reason:"timeout"});
});
