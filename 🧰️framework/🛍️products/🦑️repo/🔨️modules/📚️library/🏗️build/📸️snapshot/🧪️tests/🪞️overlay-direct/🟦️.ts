/** 🪞️ Contract: a command whose root is a scratch overlay of `repo land` runs in it directly (no second copy, `inline`), and retiring an overlay removes the snapshot folder it left unless a live lane lease or a mounted volume holds it. The root table is language-agnostic.
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixtures from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {snapshotRunV1} from "../../🟦️.ts";
import {snapshotOverlayRootV1,snapshotRetireBaseV1} from "../../🪨️lane-store/🟦️.ts";

test("overlay roots are recognised from the shared table",()=>{for(const row of fixtures.overlayRoots)expect([row.root,snapshotOverlayRootV1(row.root)]).toEqual([row.root,row.overlay]);});

test("a command in an overlay runs inline without taking a snapshot",async()=>{
 const parent=mkdtempSync(join(tmpdir(),"semio-overlay-")),root=join(parent,".l","3f08","w-abc");mkdirSync(root,{recursive:true});
 try{const got=await snapshotRunV1({root,cwd:root,operation:["x"],mode:"root",entry:join(root,"x.ts"),arguments:[],environment:{}});expect(got.kind).toBe("inline");expect(existsSync(join(parent,".l"))).toBe(true);expect(existsSync(join(parent,".l","3f08","s"))).toBe(false);}finally{rmSync(parent,{recursive:true,force:true});}
});

test("retiring an overlay removes its snapshot folder but never one a live lease holds",async()=>{
 const home=mkdtempSync(join(tmpdir(),"semio-retire-")),environment={SEMIO_LAND_CACHE:home} as NodeJS.ProcessEnv,free=join(home,"o","3f08","w-1"),held=join(home,"o","3f08","w-2");
 try{
  for(const root of [free,held])mkdirSync(root,{recursive:true});
  const {snapshotBaseV1}=await import("../../🪨️lane-store/🟦️.ts"),freeBase=await snapshotBaseV1(free,environment),heldBase=await snapshotBaseV1(held,environment);
  mkdirSync(join(freeBase,"repo"),{recursive:true});mkdirSync(join(heldBase,"repo.lock"),{recursive:true});writeFileSync(join(heldBase,"repo.lock","owner"),String(process.pid));
  expect(await snapshotRetireBaseV1(free,environment)).toBe(true);expect(existsSync(freeBase)).toBe(false);
  expect(await snapshotRetireBaseV1(held,environment)).toBe(false);expect(existsSync(heldBase)).toBe(true);
 }finally{rmSync(home,{recursive:true,force:true});}
});


test("retirement waits for base custody and refuses an actually admitted lane",async()=>{
 const home=mkdtempSync(join(tmpdir(),"semio-retire-custody-")),environment={SEMIO_LAND_CACHE:home} as NodeJS.ProcessEnv,root=join(home,"o","3f08","w-1");
 try{
  mkdirSync(root,{recursive:true});const {snapshotBaseV1}=await import("../../🪨️lane-store/🟦️.ts"),{snapshotLeaseTakeV1,withSnapshotLeaseMutationV1}=await import("../../🔒️lease/🟦️.ts"),base=await snapshotBaseV1(root,environment),release=await snapshotLeaseTakeV1(base,"repo",".lock",process.pid,false);expect(release).toBeDefined();
  let unlock!:()=>void,entered!:()=>void;const held=new Promise<void>(done=>{entered=done;}),wait=new Promise<void>(done=>{unlock=done;}),gate=withSnapshotLeaseMutationV1(base,async()=>{entered();await wait;});await held;
  let done=false;const retirement=snapshotRetireBaseV1(root,environment).then(value=>{done=true;return value;});await new Promise(resolve=>setTimeout(resolve,100));expect(done).toBe(false);unlock();await gate;expect(await retirement).toBe(false);release!();expect(await snapshotRetireBaseV1(root,environment)).toBe(true);
 }finally{rmSync(home,{recursive:true,force:true});}
});
