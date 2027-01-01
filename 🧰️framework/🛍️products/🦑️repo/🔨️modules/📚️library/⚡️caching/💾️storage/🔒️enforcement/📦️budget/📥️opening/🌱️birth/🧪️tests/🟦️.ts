/** 🌱️ Contract: a partition is born as a plain folder with exactly the stated capacity, only while it is empty and nobody works in it, and content that is moved back keeps its inodes, links and clones. The verdicts are language-agnostic (`./🔣️.json`) and a Python oracle decides them independently. All of it happens in the private repository of this test.
 * @see ../🟦️.ts */
import {afterEach,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,linkSync,lstatSync,mkdirSync,readFileSync,readdirSync,renameSync,rmSync,statfsSync,symlinkSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {createIssuedResourceControlV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {privateRepositoryWorkspaceV1} from "../../../../../../../🧪️testing/🧫️private-repository/🟦️.ts";
import {pinHostFreeBytesForSizingV1} from "../../../📐️elastic/🟦️.ts";
import {repositoryPartitionBaseDirectoryV1,repositoryPartitionCapacityV1} from "../../../🟦️.ts";
import {openRepositoryCachePartitionV1} from "../../♻️reset/🟦️.ts";
import {readFolderBirthArgumentsV1} from "../📜️script.ts";
import {birthFolderPartitionV1,folderBirthVerdictV1,FolderBirthRefusedErrorV1,type FolderBirthFactsV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const GIB=fixture.gib,placement="SEMIO_RUST_PARTITION_DIRECTORY",previous=process.env[placement],free=()=>({state:"free" as const});
delete process.env[placement];
afterEach(()=>{pinHostFreeBytesForSizingV1(undefined);if(previous!==undefined)process.env[placement]=previous;});

test("the verdicts are the ones of the fixture and of the python oracle",()=>{
 const oracle=JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"}).stdout) as string[];
 for(const[index,row]of fixture.verdicts.entries())expect([row.id,folderBirthVerdictV1({capacityBytes:row.capacityGib*GIB,declaredBytes:row.declaredGib*GIB,entries:row.entries,mounted:row.mounted,use:row.use} as FolderBirthFactsV1),oracle[index]]).toEqual([row.id,row.verdict,row.verdict]);
});

test("the command takes one partition and a whole number of GiB",()=>{
 expect(readFolderBirthArgumentsV1(["rust","--capacity=48"])).toEqual({partition:"rust",capacityBytes:48*GIB});
 for(const args of [[],["rust"],["nx","--capacity=48"],["rust","--capacity=0"],["rust","--capacity=4.5"],["rust","--capacity=48","more"]])expect(()=>readFolderBirthArgumentsV1(args)).toThrow(/Usage|Aufruf/u);
});

test("move out, birth with 48 GiB on the measured host, move back, open again",async()=>{
 pinHostFreeBytesForSizingV1(undefined);
 const workspace=await privateRepositoryWorkspaceV1(),directory=repositoryPartitionBaseDirectoryV1(workspace.root,"rust"),mount=join(directory,"m"),lane=join(mount,"u","l","pdemo"),kept=join(workspace.root,".cache","r-keep");
 mkdirSync(lane,{recursive:true});writeFileSync(join(lane,"unit"),"x".repeat(4096));linkSync(join(lane,"unit"),join(lane,"hard"));symlinkSync("unit",join(lane,"soft"));if(process.platform==="darwin")expect(spawnSync("cp",["-c",join(lane,"unit"),join(lane,"clone")]).status).toBe(0);
 const facts=()=>readdirSync(lane).sort().map(name=>{const row=lstatSync(join(lane,name));return [name,row.ino,row.nlink,row.size];}),before=facts();
 await workspace.invoke(async invocation=>{
  const control=()=>createIssuedResourceControlV1(invocation,"cache:birth-test",0);
  await expect(birthFolderPartitionV1(workspace.root,"rust",48*GIB,control(),free)).rejects.toThrow(FolderBirthRefusedErrorV1);
  expect(facts()).toEqual(before);
  renameSync(mount,kept);
  await expect(birthFolderPartitionV1(workspace.root,"rust",48*GIB,control(),()=>({state:"unknown",reason:"test"}))).rejects.toThrow(/test/u);
  expect(existsSync(join(directory,"image.json"))).toBe(false);
  const host=statfsSync(workspace.root),freeBefore=host.bavail*host.bsize,started=performance.now(),outcome=await birthFolderPartitionV1(workspace.root,"rust",48*GIB,control(),free),bornMs=performance.now()-started,after=statfsSync(workspace.root);
  expect(outcome).toEqual({version:1,partition:"rust",directory,backing:"fixed.dir",capacityBytes:48*GIB});
  const receipt=JSON.parse(readFileSync(join(directory,"image.json"),"utf8")) as {maximumPhysicalBytes:number;mountDirectory?:{ino:number}};
  expect(receipt.maximumPhysicalBytes).toBe(48*GIB);expect(existsSync(join(directory,"fixed.dmg"))).toBe(false);expect(repositoryPartitionCapacityV1(workspace.root,"rust")).toBe(48*GIB);
  expect(readdirSync(join(workspace.root,".cache","b")).filter(name=>name.startsWith("birth-"))).toEqual([]);
  const born=readdirSync(mount),names=readdirSync(kept),moving=performance.now();
  expect(born.filter(name=>names.includes(name))).toEqual([]);
  for(const name of names)renameSync(join(kept,name),join(mount,name));
  const movedMs=performance.now()-moving;rmSync(kept,{recursive:true});expect(facts()).toEqual(before);
  const opened=await openRepositoryCachePartitionV1(workspace.root,"rust",control(),"existing");
  try{await opened.recheck();expect(opened.root).toBe(mount);expect(opened.maximumPhysicalBytes).toBe(48*GIB);}finally{await opened.close();}
  expect(facts()).toEqual(before);expect(readdirSync(join(workspace.root,".cache","b")).filter(name=>/stranded|^birth-|damaged/u.test(name))).toEqual([]);
  await expect(birthFolderPartitionV1(workspace.root,"rust",48*GIB,control(),free)).rejects.toMatchObject({verdict:"receipt"});
  process.stderr.write(`[birth-trial] ${JSON.stringify({freeGib:Math.round(freeBefore/GIB*10)/10,bornMs:Math.round(bornMs),movedMs:Math.round(movedMs*100)/100,hostDeltaMib:Math.round((freeBefore-after.bavail*after.bsize)/1048576),born,placeholder:receipt.mountDirectory?.ino,mount:lstatSync(mount).ino,held:lstatSync(join(directory,"v"),{throwIfNoEntry:false})?.ino})}\n`);
 },{owner:"folder-partition-birth",maximumElapsedMilliseconds:120000});
},170000);
