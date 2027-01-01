/** 🧪 Exercises revised epochs and exact journal assets in an isolated simulated source tree. */
import {expect,test} from "bun:test";
import {cp,mkdir,mkdtemp,rm,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {captureR372Predecessor,readR372Ordinary} from "./ifc-r372-source-cut.ts";
import {captureInstalledR372} from "./ifc-r372-installed.ts";
import {planR372Delta} from "./ifc-r372-delta.ts";
import {prepareR372Journal} from "./ifc-r372-publication-journal.ts";
import {inspectR372RevisedJournal} from "./ifc-r372-revised-journal.ts";
import {convergeR372} from "./ifc-r372-converge.ts";
import {claimR372Owner} from "./ifc-r372-owner-epochs.ts";
import {resumePagesJournal} from "./ifc-pages-stage-journal.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
const generated=resolve(import.meta.dirname,"🗑️generated"),priorPin="8a337375adb78fc2734d38d20a9ae6bf6e262454f2f0f6905248c9354c45b62a",nextPin="42e3fa04479139d1c953e33a0ec97c8ff0b775cff752356b9c4d090a635f80d6",plan="15cbbf6b1d03435c2c95b4e79c3a1f850b75f782c3e07249925934c30b1e08d6",registry="a".repeat(64),qualification="20261231T000000000Z-1-a",first="20261231T000000000Z-2-b",second="20261231T000000000Z-3-c",third="20261231T000000000Z-4-d";
test("isolated journal recovers a missing marker and mixed source after exclusive succession",async()=>{const directory=await mkdtemp(join(generated,"r372-revised-test-"));try{
 const checkout=join(directory,"pages"),journal=join(directory,"journal");await cp(join(generated,"r370-auth"),checkout,{recursive:true});await mkdir(join(checkout,".git"));
 const prior=captureR372Predecessor(readR372Ordinary),installed=prior?undefined:captureInstalledR372();
 const base=prior??installed!.predecessor;
 const preparedDelta=installed?{...installed.receipt,updates:installed.updates}:await planR372Delta(base);
 const {updates,...receipt}=preparedDelta,source=new Map(base),readSource=(path:string)=>source.get(path)??readR372Ordinary(path);
 const states=new Map([[first,"running"],[second,"running"],[third,"running"]]);const readRun=async(id:string)=>({id,state:states.get(id)!,command:"ifc-r372-revised-publisher"});const scope={directory,qualification,registry,plan,implementation:"c".repeat(64),readRun};
 expect((await claimR372Owner({...scope,current:first}))?.epoch).toBe(0);
 const prepared=await prepareR372Journal({checkout,priorPin,nextPin,planPin:plan,qualification,registry,publisher:first,files:receipt.files,base,updates,journalPath:journal});
 const input={journal,checkout,pin:prepared.pin,qualification,registry,readSource,initialOwner:first};const initial=await inspectR372RevisedJournal({...input,allowMixed:false});expect(initial.saved).toHaveLength(2);
 let interrupted=true,pagesInterrupted=true,physical=false;const events:string[]=[];
 const steps={owner:async()=>{},fence:()=>{expect(captureR372Predecessor(path=>base.get(path)??readR372Ordinary(path))).toBeDefined();},read:readSource,
  install:async(row:any)=>{source.set(row.target,row.after.toString("utf8"));events.push("source");if(interrupted)throw Error("interrupted before marker");},
  normalized:async()=>{events.push("normalized");for(const row of initial.saved)expect([row.entry.before,row.entry.after]).toContain(new Bun.CryptoHasher("sha256").update(readSource(row.target)!).digest("hex"));},
  build:async()=>{events.push("build");expect((await readPinnedStandaloneIfcSite(join(generated,"r372-auth"),nextPin)).size).toBe(10);},
  publish:async()=>{events.push("publish");if(pagesInterrupted)await resumePagesJournal(initial.pages,nextPin,()=>{throw Error("interrupted Pages");});expect((await resumePagesJournal(initial.pages,nextPin)).pin).toBe(nextPin);},
  physical:async()=>{events.push("physical");expect((await readPinnedStandaloneIfcSite(checkout,nextPin)).size).toBe(10);physical=true;}
 };
 await expect(convergeR372(initial.saved,steps)).rejects.toThrow("interrupted before marker");expect(physical).toBe(false);await expect(inspectR372RevisedJournal({...input,allowMixed:false})).rejects.toThrow();
 states.set(first,"failed");expect((await claimR372Owner({...scope,current:second}))?.epoch).toBe(1);const mixed=await inspectR372RevisedJournal({...input,allowMixed:true});source.set(mixed.saved[0]!.target,"tampered");await expect(inspectR372RevisedJournal({...input,allowMixed:true})).rejects.toThrow();source.set(mixed.saved[0]!.target,mixed.saved[0]!.after.toString("utf8"));interrupted=false;
 await expect(convergeR372(mixed.saved,steps)).rejects.toThrow("interrupted Pages");expect(physical).toBe(false);states.set(second,"failed");expect((await claimR372Owner({...scope,current:third}))?.epoch).toBe(2);pagesInterrupted=false;await convergeR372(mixed.saved,steps);expect(physical).toBe(true);expect(events.slice(-3)).toEqual(["publish","normalized","physical"]);expect((await inspectR372RevisedJournal({...input,allowMixed:true})).saved).toHaveLength(2);
 await writeFile(join(journal,"0-after"),"tampered");await expect(inspectR372RevisedJournal({...input,allowMixed:true})).rejects.toThrow();
 }finally{await rm(directory,{recursive:true,force:true});}});
