/** 🫥️ Contract: a read of a held snapshot uses the snapshot's own membership. A member that a remembered owner fact names and the snapshot never held is dropped: the owners that read it are observed again against the snapshot, the read continues and ends with the members of the cut, and nothing of it is fatal or volatile (cases in `./🔣️.json`, expectations from the independent oracle `./🐍️.py`, real walk and `lstat` of a real folder).
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {mkdir,mkdtemp,rm,writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import fixture from "./🔣️.json";
import {settleInventoryRoundsV1} from "../../🟦️.ts";
import {buildGraphMembershipV1,buildGraphPresentMembersV1,buildGraphWitnessedMembersV1} from "../../../../📁️workspace/🟦️.ts";
import {observationsHold} from "../../../../../👁️observation/🟨️.mjs";
import witnessFixture from "./🪪️witness.json";
import {membershipChangePathsV1} from "../../../🧲️membership-follow/🟦️.ts";

const here=dirname(fileURLToPath(import.meta.url)),limits={repairRounds:4,volatileRounds:3,inventoryRounds:12};
const oracle=JSON.parse(Bun.spawnSync(["python3","-I",join(here,"🐍️.py"),join(here,"🔣️.json")]).stdout.toString()) as Record<string,{attempts:number;reconciledAttempts:number;absent:string[];dropped:string[];forgotten:string[];members:string[];volatile:string[]}>;

async function read(scenario:(typeof fixture.scenarios)[number],immutable:boolean){
  const root=await mkdtemp(join(tmpdir(),"snapshot-membership-"));
  try{
    for(const file of scenario.snapshot){await mkdir(join(root,dirname(file)),{recursive:true});await writeFile(join(root,file),"{}");}
    const readers:Readonly<Partial<Record<string,readonly string[]>>>=scenario.readers;
    const memory=new Set(fixture.owners),filesOf=(owner:string)=>scenario.remembered.filter(file=>readers[file]?.includes(owner)),forgotten:string[]=[],dirtyEvents:unknown[]=[],attempts:number[]=[];
    const believed=new Map<string,string[]>(fixture.owners.map(owner=>[owner,filesOf(owner)]));
    const outcome=await settleInventoryRoundsV1({
      limits,orNothing:false,immutable,
      attempt:async round=>{
        attempts.push(round);
        for(const owner of fixture.owners)if(!memory.has(owner)){believed.set(owner,filesOf(owner).filter(file=>scenario.snapshot.includes(file)));memory.add(owner);}
        const files=[...new Set([...believed.values()].flat())].sort();
        return {files,digest:await buildGraphMembershipV1(root,files)};
      },
      follow:error=>({membership:(error as {code?:string}).code==="BUILD_MEMBERSHIP_CHANGED",paths:membershipChangePathsV1(root,error).map(path=>path.slice(root.length+1))}),
      forget:paths=>{const gone=fixture.owners.filter(owner=>(believed.get(owner)??[]).some(file=>paths.includes(file)));for(const owner of gone){memory.delete(owner);forgotten.push(owner);}return gone;},
      dirty:event=>dirtyEvents.push(event),
    });
    return {outcome,attempts,forgotten:[...new Set(forgotten)].sort(),dirtyEvents};
  }finally{await rm(root,{recursive:true,force:true});}
}

for(const scenario of fixture.scenarios){
  const expected=oracle[scenario.id]!;
  test("a memo that keeps naming a member the snapshot lacks is reconciled against the snapshot: the member list drops it and the read converges in its first attempt, nothing is named again: "+scenario.id,async()=>{
    const root=await mkdtemp(join(tmpdir(),"snapshot-reconcile-"));
    try{
      for(const file of scenario.snapshot){await mkdir(join(root,dirname(file)),{recursive:true});await writeFile(join(root,file),"{}");}
      const remembered=Object.keys(scenario.readers).sort(),forgotten:string[]=[];let attempts=0;
      const outcome=await settleInventoryRoundsV1({
        limits,orNothing:false,immutable:true,
        attempt:async()=>{attempts++;const {kept,absent}=await buildGraphPresentMembersV1(root,remembered);expect(absent).toEqual(expected.absent);return {files:kept,digest:await buildGraphMembershipV1(root,kept)};},
        follow:error=>({membership:true,paths:membershipChangePathsV1(root,error)}),
        forget:paths=>{forgotten.push(...paths);return [];},
      });
      expect(attempts).toBe(expected.reconciledAttempts);expect(forgotten).toEqual([]);
      expect(outcome.value!.files).toEqual(expected.members);expect(outcome.volatile).toEqual({paths:[],owners:[]});
    }finally{await rm(root,{recursive:true,force:true});}
  });
  test("a read of a held snapshot drops what the snapshot never held and ends with its own membership: "+scenario.id,async()=>{
    const {outcome,attempts,forgotten}=await read(scenario,true);
    expect(attempts.length).toBe(expected.attempts);
    expect(forgotten).toEqual(expected.forgotten);
    expect(outcome.value!.files).toEqual(expected.members);
    expect(outcome.volatile).toEqual({paths:expected.volatile,owners:[]});
    expect(await read({...scenario,remembered:scenario.snapshot},true).then(row=>row.outcome.value!.digest)).toBe(outcome.value!.digest);
  });
  test("the same members are followed by a read of the live tree: "+scenario.id,async()=>{
    const {outcome,attempts}=await read(scenario,false);
    expect(attempts.length).toBe(expected.attempts);
    expect(outcome.value!.files).toEqual(expected.members);
  });
}

test("a snapshot member named twice, and a failure that names no path, are still defects that end the read",async()=>{
  const failure=Object.assign(Error("moved"),{code:"BUILD_MEMBERSHIP_CHANGED"});let attempts=0;
  await expect(settleInventoryRoundsV1({limits,orNothing:false,immutable:true,attempt:async()=>{attempts++;throw failure;},follow:()=>({membership:true,paths:["gone.txt"]}),forget:()=>[]})).rejects.toBe(failure);
  expect(attempts).toBe(2);attempts=0;
  await expect(settleInventoryRoundsV1({limits,orNothing:false,immutable:true,attempt:async()=>{attempts++;throw failure;},follow:()=>({membership:true,paths:[]}),forget:()=>[]})).rejects.toBe(failure);
  expect(attempts).toBe(1);
});

test("live reconciliation witnesses omitted members until their exact types change",async()=>{
  const root=await mkdtemp(join(tmpdir(),"live-membership-witness-"));
  try{
    for(const entry of witnessFixture.entries){if(entry.kind==="file")await writeFile(join(root,entry.name),"data");else if(entry.kind==="directory")await mkdir(join(root,entry.name));}
    const result=await buildGraphWitnessedMembersV1(root,witnessFixture.entries.map(entry=>entry.name));
    expect(result.kept).toEqual(witnessFixture.kept);
    expect(result.absent).toEqual(witnessFixture.absent);
    expect(result.observations.map(row=>({name:row.path.slice(root.length+1),kind:row.kind,fact:row.fact}))).toEqual(witnessFixture.observations);
    expect(await observationsHold(result.observations)).toBe(true);
    await writeFile(join(root,witnessFixture.appears),"new");
    expect(await observationsHold(result.observations)).toBe(false);
  }finally{await rm(root,{recursive:true,force:true});}
});
