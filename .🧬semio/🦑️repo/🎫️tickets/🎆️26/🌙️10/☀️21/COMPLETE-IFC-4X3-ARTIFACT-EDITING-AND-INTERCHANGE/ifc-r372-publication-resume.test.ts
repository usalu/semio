/** 🧪 Exercises authenticated retry and stopped-owner fencing on isolated Pages bytes. */
import {expect,test} from "bun:test";
import {plugin} from "bun";
import {cp,mkdir,mkdtemp,rm,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {captureR372Predecessor,readR372Ordinary} from "./ifc-r372-source-cut.ts";
import {planR372Delta} from "./ifc-r372-delta.ts";
import {resumePagesJournal} from "./ifc-pages-stage-journal.ts";

const generated=resolve(import.meta.dirname,"🗑️generated"),priorPin="8a337375adb78fc2734d38d20a9ae6bf6e262454f2f0f6905248c9354c45b62a",nextPin="42e3fa04479139d1c953e33a0ec97c8ff0b775cff752356b9c4d090a635f80d6",planPin="15cbbf6b1d03435c2c95b4e79c3a1f850b75f782c3e07249925934c30b1e08d6";
const qualification="20261231T000000000Z-1-a",publisher="20261231T000000000Z-2-b",current="20261231T000000000Z-3-c",registry="a".repeat(64);

test("recovery requires the stopped recorded owner and exact durable plan",async()=>{
 const base=captureR372Predecessor(readR372Ordinary)!,{updates,...receipt}=await planR372Delta(base);
 const temp=await mkdtemp(join(generated,"r372-resume-test-"));
 try{
  const checkout=join(temp,"pages"),journalPath=join(temp,"journal"),runs=join(temp,"runs"),run=join(runs,publisher);
  await cp(join(generated,"r370-auth"),checkout,{recursive:true});await mkdir(join(checkout,".git"));await mkdir(run,{recursive:true});
  const module=resolve(import.meta.dirname,"ifc-r372-publication-journal.ts"),source=await Bun.file(module).text(),before='const runs=resolve(".cache/f/runs")';
  expect(source.split(before)).toHaveLength(2);
  const injected=source.replace(before,()=>`const runs=resolve(${JSON.stringify(runs)})`);
  plugin({name:"r372-isolated-run-receipt",setup(build){build.onLoad({filter:/ifc-r372-publication-journal[.]ts$/u},({path})=>path===module?{contents:injected,loader:"ts",resolveDir:import.meta.dirname}:undefined);}});
  const {prepareR372Journal,openR372Journal}=await import(pathToFileURL(module).href);
  const common={checkout,priorPin,nextPin,planPin,qualification,registry};
  const prepared=await prepareR372Journal({...common,publisher,files:receipt.files,base,updates,journalPath});
  const marker=JSON.stringify({journalPrepared:true,journalPin:prepared.pin,qualification,registry})+"\n";
  const record=(state:string)=>JSON.stringify({id:publisher,state,command:"repo tools exec bun -- ifc-r372-qualify-publish.ts --apply"});
  await writeFile(join(run,"run.json"),record("running"));await writeFile(join(run,"output.log"),marker);
  const args={...common,pin:prepared.pin,current,journalPath};
  await expect(openR372Journal(args)).rejects.toThrow(/active/);
  await writeFile(join(run,"run.json"),record("failed"));
  const scope=await openR372Journal(args);
  await expect(resumePagesJournal(scope.pages,nextPin,()=>{throw Error("interrupt");})).rejects.toThrow("interrupt");
  const recovered=await openR372Journal(args);
  expect((await resumePagesJournal(recovered.pages,nextPin)).pin).toBe(nextPin);
  expect((await resumePagesJournal(recovered.pages,nextPin)).changed).toBe(0);
  await writeFile(join(run,"output.log"),"wrong journal authority\n");
  await expect(openR372Journal(args)).rejects.toThrow(/authority/);
 }finally{await rm(temp,{recursive:true,force:true});}
});
