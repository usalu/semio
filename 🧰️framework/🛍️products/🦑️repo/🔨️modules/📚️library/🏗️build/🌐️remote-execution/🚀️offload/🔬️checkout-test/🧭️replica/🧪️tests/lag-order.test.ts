import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fleetCheckoutReplicaV1} from "../🟦️.ts";
import {replicaCutPathV1} from "../../../../../../../🤝️shared-worktree/🔁️replica/✂️live-cut/🟦️.ts";
import type {PeerReplicaV1} from "../🪜️lag/🟦️.ts";

/** 🪜️ Contract: `peers()` hands out the workers that cover the requester's cut before those whose position is unknown and those that are behind; a worker that is behind is not asked while another one covers it; nobody is dropped; without an own cut or without attestations the order is the old one. */
const now=1_700_000_000_000,roots:string[]=[];
const need={"g1-m02":{segment:121,bytes:83537},"g1-server":{segment:1489,bytes:1118600}};
const fleet=(names:readonly string[],cut:boolean)=>{
 const root=mkdtempSync(join(tmpdir(),"lag-")),store=join(root,"store");roots.push(root);
 mkdirSync(join(root,".cache","f"),{recursive:true});
 writeFileSync(join(root,".cache","f","machine.json"),JSON.stringify({version:1,originId:"g1-self",groupId:"g1",storeRoot:store,key:"k"}));
 for(const name of ["g1-self",...names]){const directory=join(store,"v1","origins",name);mkdirSync(directory,{recursive:true});writeFileSync(join(directory,"ready.json"),JSON.stringify({version:1,origin:name,platform:"windows",ready:true,state:"ready",updatedMs:now-1000,stage:"workspace"}));}
 if(cut)writeFileSync(replicaCutPathV1(root),JSON.stringify({version:1,origin:"g1-self",wallMs:now-1000,cursors:need}));
 return root;
};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const attestations:Record<string,PeerReplicaV1|"throws"|undefined>={
 "g1-behind":{wallMs:now-20_000,cursors:{...need,"g1-server":{segment:1489,bytes:1106422}}},
 "g1-covers":{wallMs:now-20_000,cursors:{...need}},
 "g1-covers2":{wallMs:now-5_000,cursors:{...need,"g1-server":{segment:1490,bytes:0}}},
 "g1-unknown":undefined,
 "g1-stale":{wallMs:now-600_000,cursors:{}},
 "g1-throws":"throws",
};
const read=async(origin:string):Promise<PeerReplicaV1|undefined>=>{const row=attestations[origin];if(row==="throws")throw Error("unreadable");return row;};

test("a worker that is behind is asked last, covering workers first, unknown ones between, and nobody is dropped",async()=>{
 const names=["g1-behind","g1-covers","g1-covers2","g1-unknown","g1-stale","g1-throws"],view=fleetCheckoutReplicaV1(fleet(names,true),()=>now,undefined,undefined,read)!;
 for(let round=0;round<25;round++){
  const order=await view.peers!("win32-x64");
  expect(order.length).toBe(6);
  expect(new Set(order.slice(0,2))).toEqual(new Set(["g1-covers","g1-covers2"]));
  expect(new Set(order.slice(2,5))).toEqual(new Set(["g1-unknown","g1-stale","g1-throws"]));
  expect(order[5]).toBe("g1-behind");
 }
});

test("with only a lagging worker it is still asked; named workers and an unknown own cut keep the old behaviour",async()=>{
 const lone=fleetCheckoutReplicaV1(fleet(["g1-behind"],true),()=>now,undefined,undefined,read)!;
 expect(await lone.peers!("win32-x64")).toEqual(["g1-behind"]);
 const blind=fleetCheckoutReplicaV1(fleet(["g1-behind","g1-covers"],false),()=>now,undefined,undefined,read)!;
 expect(new Set(await blind.peers!("win32-x64"))).toEqual(new Set(["g1-behind","g1-covers"]));
 const named=fleetCheckoutReplicaV1(fleet(["g1-behind","g1-covers"],true),()=>now,undefined,undefined,read)!;
 expect(await named.peers!("win32-x64",undefined,"g1-behind")).toEqual(["g1-behind"]);
});

test("the default reader takes the cursors out of the published attestation of each worker",async()=>{
 const root=fleet(["g1-behind","g1-covers"],true),store=join(root,"store"),real=JSON.parse(readFileSync(join(import.meta.dir,"lag-attest.json"),"utf8"));
 for(const [name,server] of [["g1-behind",1106422],["g1-covers",1118600]] as const)writeFileSync(join(store,"v1","origins",name,"attest.json"),JSON.stringify({...real,originId:name,wallMs:now-10_000,cursors:{...real.cursors,"g1-m02":need["g1-m02"],"g1-server":{segment:1489,bytes:server}}}));
 const view=fleetCheckoutReplicaV1(root,()=>now)!;
 for(let round=0;round<10;round++)expect(await view.peers!("win32-x64")).toEqual(["g1-covers","g1-behind"]);
});
