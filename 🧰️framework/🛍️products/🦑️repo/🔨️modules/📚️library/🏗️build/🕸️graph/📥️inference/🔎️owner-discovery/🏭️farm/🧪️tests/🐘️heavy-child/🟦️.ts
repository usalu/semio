/** 🐘️ Contract: a giant owner discovered in a child process of its own answers the same admission facts and the same observed rows as its discovery in the parent, the child is closed after its answer (one giant at a time, the memory goes back to the operating system), the child is booked in the memory plan at the peak a giant measured, and a plan without room, a farm that is off or a child that cannot answer rejects with a typed code so the caller discovers the owner itself.
 * @see ../../🟨️.mjs `ownerFactsHeavyV1` */
import {expect,test} from "bun:test";
import {spawn as nodeSpawn} from "node:child_process";
import {readBuildOwnerRegistryV1} from "../../../../../🚪️admission/🟦️.ts";
import {ownerRegistryDigestV1} from "../../../../../🧾️registry-reads/🟨️.mjs";
import {loadedGraphAdmissionFormatV1} from "../../../../../🔐️authority/🟦️.ts";
import * as producer from "../../../../🟨️.mjs";
import {captureObservedSourceInputsV1,withObservationRoundV1} from "../../../../../../👁️observation/🟨️.mjs";
import {OWNER_FARM_V1,ownerFactsHeavyV1} from "../../🟨️.mjs";

const root=process.cwd(),registry=readBuildOwnerRegistryV1(JSON.parse(producer.readBuildOwnerRegistrySourceV1(root,"current")));
const owner=registry.owners.find(row=>row.name==="@semio-tech/framework-renderer-react")??registry.owners[0]!;
const request=(epoch:string)=>({owner:owner.name,targets:[] as string[],inputs:[] as string[],selection:{kind:"all"},registryDigest:ownerRegistryDigestV1(registry),format:loadedGraphAdmissionFormatV1,epoch});
const granted={workers:1,release:()=>undefined};

test("the child answers the same facts and the same rows as the parent, and is gone afterwards",async()=>{
 await producer.libraryBootstrap;producer.prepareSourceAnalysesV1();
 const here=await withObservationRoundV1(()=>captureObservedSourceInputsV1(()=>producer.discoverBuildOwnerAdmissionFactsV1(owner,[],registry,{workspaceRoot:root,selection:{kind:"all"},nativeCache:new Map(),nativeClosures:new Map(),preparationControl:{advance:async()=>{}}},[]),undefined,false));
 const children:{pid:number;exited:boolean}[]=[];
 const spawn=(command:string,args:string[],options:never)=>{const child=nodeSpawn(command,args,options),row={pid:child.pid!,exited:false};children.push(row);child.on("exit",()=>{row.exited=true;});return child;};
 const there=await ownerFactsHeavyV1(root,request("e1"),{reserve:()=>granted,spawn}) as {facts:unknown;rows:readonly unknown[]};
 expect(JSON.stringify(there.facts)).toBe(JSON.stringify(here.value));
 const key=(row:unknown)=>JSON.stringify(row),left=here.observations.map(key).sort(),right=there.rows.map(key).sort();
 expect(right.length).toBe(left.length);expect(right).toEqual(left);
 expect(children.length).toBe(1);
 for(let wait=0;wait<100&&!children[0]!.exited;wait++)await Bun.sleep(50);
 expect(children[0]!.exited).toBe(true);
},180000);

test("giants are discovered one at a time, each in its own child, and each child is booked at the measured peak",async()=>{
 let live=0,peak=0,booked:number[]=[];const spawn=(command:string,args:string[],options:never)=>{const child=nodeSpawn(command,args,options);live++;peak=Math.max(peak,live);child.on("exit",()=>{live--;});return child;};
 const reserve=(wanted:number,options:{policy:{childBytes:number}})=>{booked.push(options.policy.childBytes);return{...granted,workers:wanted};};
 const answers=await Promise.all([ownerFactsHeavyV1(root,request("a"),{reserve:reserve as never,spawn}),ownerFactsHeavyV1(root,request("b"),{reserve:reserve as never,spawn})]);
 expect(answers.length).toBe(2);expect(JSON.stringify((answers[0] as {facts:unknown}).facts)).toBe(JSON.stringify((answers[1] as {facts:unknown}).facts));
 expect(peak).toBe(1);expect(booked).toEqual([OWNER_FARM_V1.heavyChildBytes,OWNER_FARM_V1.heavyChildBytes]);
 expect(OWNER_FARM_V1.heavyChildBytes).toBeGreaterThanOrEqual(3.5*1024**3);expect(OWNER_FARM_V1.heavyRows).toBe(50000);
},240000);

test("a plan without room, a farm that is off and an aborted request reject with a typed code and start no child",async()=>{
 let started=0;const spawn=(command:string,args:string[],options:never)=>{started++;return nodeSpawn(command,args,options);};
 await expect(ownerFactsHeavyV1(root,request("n"),{reserve:()=>({workers:0,release:()=>undefined}),spawn})).rejects.toMatchObject({code:"OWNER_FARM_HEAVY_REFUSED"});
 await expect(ownerFactsHeavyV1(root,request("o"),{environment:{[OWNER_FARM_V1.environment]:OWNER_FARM_V1.disabledValue},spawn})).rejects.toMatchObject({code:"OWNER_FARM_HEAVY_OFF"});
 const stop=new AbortController();stop.abort(new Error("stopped"));
 await expect(ownerFactsHeavyV1(root,request("p"),{reserve:()=>granted,spawn,signal:stop.signal})).rejects.toThrow("stopped");
 expect(started).toBe(0);
});
