/** 🧪 Exercises no-marker authentication against isolated prior Pages assets. */
import {expect,test} from "bun:test";
import {cp,mkdir,mkdtemp,rm,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {captureR372Predecessor,readR372Ordinary} from "./ifc-r372-source-cut.ts";
import {planR372Delta} from "./ifc-r372-delta.ts";
import {prepareR372Journal} from "./ifc-r372-publication-journal.ts";
import {inspectR372Recovery} from "./ifc-r372-recovery-state.ts";
import {claimR372RecoveryEpoch} from "./ifc-r372-recovery-lease.ts";
import {resumePagesJournal} from "./ifc-pages-stage-journal.ts";

const generated=resolve(import.meta.dirname,"🗑️generated"),priorPin="8a337375adb78fc2734d38d20a9ae6bf6e262454f2f0f6905248c9354c45b62a",nextPin="42e3fa04479139d1c953e33a0ec97c8ff0b775cff752356b9c4d090a635f80d6",planPin="15cbbf6b1d03435c2c95b4e79c3a1f850b75f782c3e07249925934c30b1e08d6";
const qualification="20261231T000000000Z-1-a",publisher="20261231T000000000Z-2-b",registry="a".repeat(64);

test("unmarked stopped owner is inspected only against exact prior live state",async()=>{
 const base=captureR372Predecessor(readR372Ordinary)!,{updates,...receipt}=await planR372Delta(base);
 const temp=await mkdtemp(join(generated,"r372-state-test-"));
 try{
  const checkout=join(temp,"pages"),journalPath=join(temp,"journal");await cp(join(generated,"r370-auth"),checkout,{recursive:true});await mkdir(join(checkout,".git"));
  const common={checkout,priorPin,nextPin,planPin,qualification,registry},prepared=await prepareR372Journal({...common,publisher,files:receipt.files,base,updates,journalPath});
  const readRun=async(id:string)=>({id,state:"failed",command:"repo ifc-r372-qualify-publish --apply"}),readLog=async()=>"",input={journal:journalPath,checkout,pin:prepared.pin,qualification,registry,readSource:readR372Ordinary,readRun,readLog,allowMixed:false};
  const inspected=await inspectR372Recovery(input);expect(inspected.saved).toHaveLength(2);expect(inspected.hasEpoch).toBe(false);
  await expect(inspectR372Recovery({...input,pin:"0".repeat(64)})).rejects.toThrow();
  await expect(inspectR372Recovery({...input,readRun:async(id:string)=>({id,state:"running",command:"ifc-r372-qualify-publish --apply"})})).rejects.toThrow();
  await expect(inspectR372Recovery({...input,readLog:async()=>'{"journalPrepared":true,"journalPin":"x"}\n'})).rejects.toThrow(/marker/);
  const target=inspected.saved[0]!.target;
  await expect(inspectR372Recovery({...input,readSource:path=>path===target?updates.get(path):readR372Ordinary(path)})).rejects.toThrow();
  expect((await inspectR372Recovery({...input,allowMixed:true,readSource:path=>path===target?updates.get(path):readR372Ordinary(path)})).saved).toHaveLength(2);
  await writeFile(join(checkout,"app.js"),"unowned");
  await expect(inspectR372Recovery(input)).rejects.toThrow(/unowned|changed/i);
 }finally{await rm(temp,{recursive:true,force:true});}
});

test("interrupted no-marker recovery resumes under the next exclusive epoch without live source writes",async()=>{
 const base=captureR372Predecessor(readR372Ordinary)!,{updates,...receipt}=await planR372Delta(base);
 const temp=await mkdtemp(join(generated,"r372-state-test-")),first="20261231T000000000Z-3-c",second="20261231T000000000Z-4-d";
 try{
  const checkout=join(temp,"pages"),journalPath=join(temp,"journal");await cp(join(generated,"r370-auth"),checkout,{recursive:true});await mkdir(join(checkout,".git"));
  const common={checkout,priorPin,nextPin,planPin,qualification,registry},prepared=await prepareR372Journal({...common,publisher,files:receipt.files,base,updates,journalPath});
  const states=new Map([[publisher,"failed"],[first,"running"],[second,"running"]]),readRun=async(id:string)=>({id,state:states.get(id)!,command:id===publisher?"ifc-r372-qualify-publish --apply":"ifc-r372-recovery-sidecar --recover"}),readLog=async()=>"",overrides=new Map<string,string>(),readSource=(path:string)=>overrides.get(path)??readR372Ordinary(path);
  const scope={journal:journalPath,checkout,pin:prepared.pin,qualification,registry,readSource,readRun,readLog};
  const initial=await inspectR372Recovery({...scope,allowMixed:false});
  expect((await claimR372RecoveryEpoch({directory:journalPath,journalPin:prepared.pin,qualification,registry,originalPublisher:publisher,current:first,readRun}))?.epoch).toBe(0);
  overrides.set(initial.saved[0]!.target,initial.saved[0]!.after.toString("utf8"));
  await expect(resumePagesJournal(initial.pages,nextPin,()=>{throw Error("interrupt");})).rejects.toThrow("interrupt");
  states.set(first,"failed");
  const mixed=await inspectR372Recovery({...scope,allowMixed:true});expect(mixed.hasEpoch).toBe(true);
  expect((await claimR372RecoveryEpoch({directory:journalPath,journalPin:prepared.pin,qualification,registry,originalPublisher:publisher,current:second,readRun}))?.epoch).toBe(1);
  overrides.set(mixed.saved[1]!.target,mixed.saved[1]!.after.toString("utf8"));
  expect((await resumePagesJournal(mixed.pages,nextPin)).pin).toBe(nextPin);
  expect((await inspectR372Recovery({...scope,allowMixed:true})).saved).toHaveLength(2);
 }finally{await rm(temp,{recursive:true,force:true});}
});
