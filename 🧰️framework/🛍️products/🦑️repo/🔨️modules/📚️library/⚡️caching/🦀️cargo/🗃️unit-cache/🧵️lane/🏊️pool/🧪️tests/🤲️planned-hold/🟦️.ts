import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{holdPlannedLaneV1,poolBoundsV1,poolOwnerKeyV1,readPoolV1}from"../../🟦️.ts";
import{crateKeyV1,enterLaneV1,lanePathsV1,workspaceKeyV1}from"../../../🟦️.ts";
import fixture from"./🔣️.json"with{type:"json"};

/** 🤲️ Contract: the idle lane a component is about to take is held before the command asks for image headroom, because a shortfall there makes the native collector remove every idle lane nobody holds; Python judges the same lane record. */
const python=Bun.which("python3")??Bun.which("python");
test("the lane a component is about to take is no longer collectable while the command waits for headroom",()=>{
 expect(python,"an independent Python is required").toBeTruthy();
 for(const row of fixture.requests){
  const root=mkdtempSync(join(tmpdir(),"planned-hold-"));
  try{
   const built=fixture.built,owner=(pair:readonly string[])=>({session:pair[0]!,agent:pair[1]!});
   enterLaneV1(root,"p000001",owner(built.owner),built.crates,built.flavour,root,built.origin).release();
   const choice=holdPlannedLaneV1(root,{workspace:workspaceKeyV1(root),crateKey:crateKeyV1(row.crates),owner:poolOwnerKeyV1(owner(row.owner)),flavour:built.flavour,origin:row.origin,share:"owner"},poolBoundsV1(Number.MAX_SAFE_INTEGER),Date.now());
   expect<string>(choice.kind,row.name).toBe(row.choice);
   expect(readPoolV1(root,Date.now()).find(lane=>lane.id==="p000001")!.held,row.name).toBe(!row.collectable);
   const model=spawnSync(python!,["-I",join(import.meta.dir,"🐍️.py"),lanePathsV1(root,"p000001").metadata,String(Date.now())],{encoding:"utf8"});
   expect(model.status,model.stderr).toBe(0);
   expect(JSON.parse(model.stdout),row.name).toEqual({collectable:row.collectable});
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});
