/** 🧪 Verifies source and Pages recovery authority using isolated ticket assets. */
import {expect,test} from "bun:test";
import {cp,mkdir,mkdtemp,rm,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {captureR372Predecessor,readR372Ordinary} from "./ifc-r372-source-cut.ts";
import {planR372Delta} from "./ifc-r372-delta.ts";
import {openR372Journal,prepareR372Journal} from "./ifc-r372-publication-journal.ts";

const generated=resolve(import.meta.dirname,"🗑️generated"),priorPin="8a337375adb78fc2734d38d20a9ae6bf6e262454f2f0f6905248c9354c45b62a",nextPin="42e3fa04479139d1c953e33a0ec97c8ff0b775cff752356b9c4d090a635f80d6",planPin="15cbbf6b1d03435c2c95b4e79c3a1f850b75f782c3e07249925934c30b1e08d6";
const qualification="20261231T192749548Z-65821-us9lsa",publisher="20261231T192749548Z-65821-us9lsa",registry="a".repeat(64);

test("source, metadata and Pages snapshots are authenticated before recovery",async()=>{
 const base=captureR372Predecessor(readR372Ordinary);expect(base).toBeDefined();
 const {updates,...receipt}=await planR372Delta(base!);
 const temp=await mkdtemp(join(generated,"r372-journal-test-"));
 try{
  const checkout=join(temp,"pages"),journalPath=join(temp,"journal");
  await cp(join(generated,"r370-auth"),checkout,{recursive:true});await mkdir(join(checkout,".git"));
  const common={checkout,priorPin,nextPin,planPin,qualification,registry};
  const prepared=await prepareR372Journal({...common,publisher,files:receipt.files,base:base!,updates,journalPath});
  const opened=await openR372Journal({...common,pin:prepared.pin,current:publisher,journalPath});
  expect(opened.saved).toHaveLength(2);expect(opened.pages.pin).toMatch(/^[a-f0-9]{64}$/u);
  await expect(openR372Journal({...common,pin:"0".repeat(64),current:publisher,journalPath})).rejects.toThrow();
  await writeFile(join(journalPath,"0-after"),"tampered");
  await expect(openR372Journal({...common,pin:prepared.pin,current:publisher,journalPath})).rejects.toThrow();
 }finally{await rm(temp,{recursive:true,force:true});}
});
