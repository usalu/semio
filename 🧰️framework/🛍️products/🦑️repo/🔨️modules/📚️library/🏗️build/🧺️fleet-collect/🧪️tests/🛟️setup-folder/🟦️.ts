/** 🛟️ Contract: the explicit class `setup-folder` of `repo fleet collect` puts an empty `.git` into the machine's own setup folder and nowhere else, never through a link, never over something that lies there; it removes and lists nothing, a dry run makes nothing, and it names version and checksum of the two copies of the mesh program without their contents.
 * @see ../../🛟️setup-folder/🟦️.ts, ./🐍️.py */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {existsSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {createFleetCollectPickupV1,createFleetCollectRequestV1,FLEET_COLLECT_CLASSES_V1,FLEET_COLLECT_POLICY_V1 as P,FLEET_COLLECT_PRESSURE_CLASSES_V1,fleetCollectProblemV1,readFleetCollectResultV1,writeFleetCollectRequestV1,type FleetCollectIoV1,type FleetCollectSigningV1} from "../../🟦️.ts";
import {fleetCollectArgumentsV1} from "../../⌨️command/🟦️.ts";
import {realFleetCollectorsV1} from "../../🔌️real/🟦️.ts";
import {protectSetupFolderV1,setupFolderStateV1,type SetupFolderPortsV1} from "../../🛟️setup-folder/🟦️.ts";
import table from "./🔣️.json" with {type:"json"};

const made:string[]=[],posix=process.platform!=="win32";
afterAll(()=>{for(const path of made)rmSync(path,{recursive:true,force:true});});
const folder=():string=>{const path=mkdtempSync(join(tmpdir(),"semio-setup-folder-"));made.push(path);return path;};
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex");
const tree=(root:string,at:string=""):string[]=>readdirSync(join(root,at),{withFileTypes:true}).flatMap(row=>{const path=at===""?row.name:`${at}/${row.name}`;return row.isDirectory()?[path+"/",...tree(root,path)]:[path];}).sort();

/** 🏠️ A made-up home folder as a case describes it; the machine it stands for is always g1-m02's folder unless the case names none. */
function home(row:typeof table.cases[number]):string{
 const root=folder(),path=join(root,"semio-g1-m02-setup"),elsewhere=join(root,"elsewhere");
 mkdirSync(elsewhere);writeFileSync(join(elsewhere,"far.txt"),"far");
 if(row.entry==="link")symlinkSync(elsewhere,path);
 else if(row.entry==="file")writeFileSync(path,"file");
 else if(row.entry!=="none"){
  mkdirSync(path);writeFileSync(join(path,"kept.txt"),"kept");
  if(row.mark==="folder")mkdirSync(join(path,".git"));
  if(row.mark==="file")writeFileSync(join(path,".git"),"gitdir: x");
  if(row.mark==="link")symlinkSync(join(root,"nowhere"),join(path,".git"));
 }
 return root;
}
const ports=(root:string,origin:string|null,asked:string[]=[]):SetupFolderPortsV1=>({home:root,origin:origin??undefined,installed:join(root,"mesh"),sealed:join(root,"gate"),lstat:path=>{asked.push(path);return lstatSync(path,{throwIfNoEntry:false});},realpath:path=>realpathSync(path),read:path=>{try{return readFileSync(path);}catch{return undefined;}},mkdir:path=>{asked.push(`mkdir ${path}`);mkdirSync(path);}});
const cases=table.cases.filter(row=>posix||row.entry!=="link"&&row.mark!=="link");

test("the case table and an independent reader agree",()=>{
 const run=spawnSync(testPythonV1()!,["-I",join(import.meta.dirname,"🐍️.py"),join(import.meta.dirname,"🔣️.json")],{encoding:"utf8"});
 expect(run.stderr).toBe("");
 expect(JSON.parse(run.stdout)).toEqual(table.cases.map(row=>[row.id,row.state,row.makes]));
});

test.each(cases.map(row=>[row.id,row] as const))("%s",(_,row)=>{
 const root=home(row),before=tree(root),asked:string[]=[],own=ports(root,row.origin,asked);
 expect(setupFolderStateV1(own).state).toBe(row.state as never);
 const dry=protectSetupFolderV1(own,{dryRun:true});
 expect(tree(root)).toEqual(before);expect(dry.items).toEqual([]);expect(dry.keptItems![0]!.reason).toBe(row.state);
 const done=protectSetupFolderV1(own,{dryRun:false});
 expect(tree(root)).toEqual(row.makes?[...before,"semio-g1-m02-setup/.git/"].sort():before);
 expect(done.items!.map(item=>item.reason)).toEqual(row.makes?["setup-protected"]:[]);
 expect(asked.filter(path=>path.startsWith("mkdir "))).toEqual(row.makes?[`mkdir ${join(root,"semio-g1-m02-setup",".git")}`]:[]);
 expect(asked.every(path=>path.replace("mkdir ","").startsWith(join(root,"semio-")))).toBe(true);
 if(row.makes){expect(readdirSync(join(root,"semio-g1-m02-setup",".git"))).toEqual([]);expect(protectSetupFolderV1(own,{dryRun:false}).keptItems![0]!.reason).toBe("setup-was-protected");}
});

test("both copies of the program are named by version and checksum, a missing file is named, contents stay",()=>{
 const root=folder(),put=(path:string,text:string)=>{mkdirSync(join(root,path,".."),{recursive:true});writeFileSync(join(root,path),text);},secret="export const meshGateVersionV1=41;\nSECRET LINE";
 put("mesh/mesh.mjs",secret);put("mesh/mesh-schema.json",'{"gateVersion": 41}');put("gate/🟨️.mjs","export const meshGateVersionV1=39;");put("gate/🚨️emergency/🧽️reclaim/🟨️.mjs","no version");
 const lines:string[]=[],outcome=protectSetupFolderV1(ports(root,"g1-m02"),{dryRun:false,report:line=>lines.push(line)});
 expect(outcome.keptItems!.slice(1).map(row=>[row.path,row.reason])).toEqual([
  [`installed mesh.mjs 41 sha256:${sha(secret)}`,"program-copy"],[`installed mesh-schema.json 41 sha256:${sha('{"gateVersion": 41}')}`,"program-copy"],["installed 🚨️emergency/🧽️reclaim/🟨️.mjs","program-missing"],
  [`sealed 🟨️.mjs 39 sha256:${sha("export const meshGateVersionV1=39;")}`,"program-copy"],["sealed 🧬️schema/🔣️.json","program-missing"],[`sealed 🚨️emergency/🧽️reclaim/🟨️.mjs sha256:${sha("no version")}`,"program-copy"]]);
 expect(JSON.stringify([outcome,lines])).not.toContain("SECRET");
 expect(lines.every(line=>line.includes(" / "))).toBe(true);
 expect(fleetCollectProblemV1("Result",{version:1,kind:"collect-result",id:"0123456789ab",requester:"g1-server",origin:"g1-m02",state:"done",dryRun:false,startedAtMs:1,updatedAtMs:2,progress:{done:1,total:1,current:null},classes:[{class:"setup-folder",state:"done",...outcome}]})).toBeUndefined();
});

test("the class is asked for by name only and has its collector on the worker",()=>{
 expect([...P.explicitClasses] as string[]).toContain("setup-folder");expect([...P.classes] as string[]).not.toContain("setup-folder");
 expect(Object.keys(realFleetCollectorsV1({root:"/nowhere",environment:{}}))).toContain("setup-folder");
});

test("the real collector looks below the home it is given and finds the program copies by the entry folder",async()=>{
 const root=folder(),checkout=folder(),entry=join(root,"fleet","entry");
 mkdirSync(join(checkout,".cache","f"),{recursive:true});writeFileSync(join(checkout,".cache","f","machine.json"),JSON.stringify({version:1,originId:"g1-m02",groupId:"g1",storeRoot:join(checkout,"store"),key:"k"}));
 mkdirSync(join(root,"semio-g1-m02-setup"));mkdirSync(join(root,"fleet","mesh"),{recursive:true});writeFileSync(join(root,"fleet","mesh","mesh.mjs"),"meshGateVersionV1=41");
 const run=realFleetCollectorsV1({root:checkout,environment:{SEMIO_FLEET_ENTRY_DIR:entry},home:root})["setup-folder"]!;
 const outcome=await run({dryRun:false,signal:new AbortController().signal,report:()=>{},advance:()=>{}});
 expect(outcome.items!.map(row=>row.reason)).toEqual(["setup-protected"]);expect(existsSync(join(root,"semio-g1-m02-setup",".git"))).toBe(true);
 expect(outcome.keptItems!.map(row=>row.path)[0]).toStartWith("installed mesh.mjs 41 sha256:");
});

test("a call that names no class asks for the routine ones, for every worker too, and no worker starts this class by itself",()=>{
 for(const words of [["collect","--all"],["collect","g1-m02"],["collect","--all","--dry-run"]]){const asked=fleetCollectArgumentsV1(words) as {classes:readonly string[]};expect(asked.classes).toEqual([...P.classes]);expect(asked.classes).not.toContain("setup-folder");}
 expect(FLEET_COLLECT_PRESSURE_CLASSES_V1 as readonly string[]).not.toContain("setup-folder");
 expect(fleetCollectArgumentsV1(["collect","g1-m02","--what=setup-folder"])).toMatchObject({targets:["g1-m02"],all:false,classes:["setup-folder"]});
});

test("the worker runs this one class for the request and no other collector beside it",async()=>{
 const files=new Map<string,Map<string,string>>(),of=(origin:string)=>files.get(origin)??files.set(origin,new Map()).get(origin)!,ran:string[]=[],now=1_800_000_000_000;
 const io:FleetCollectIoV1={origins:()=>[...files.keys()].sort(),files:origin=>[...of(origin).keys()].sort(),read:(origin,name)=>of(origin).get(name),present:(origin,name)=>of(origin).has(name),write:(origin,name,text)=>{of(origin).set(name,text);},remove:(origin,name)=>{of(origin).delete(name);}};
 const signing=(origin:string):FleetCollectSigningV1=>({sign:(_,__,text)=>({origin,signature:`${origin}:${sha(text)}${sha(text)}`}),verify:async(who,_,__,text,signature)=>signature===`${who}:${sha(text)}${sha(text)}`});
 of("g1-m02");
 const request=writeFleetCollectRequestV1(io,signing("g1-server"),createFleetCollectRequestV1({requester:"g1-server",target:"g1-m02",classes:["setup-folder"],dryRun:false,nowMs:now}),now);
 const collectors=Object.fromEntries(FLEET_COLLECT_CLASSES_V1.map(name=>[name,async()=>{ran.push(name);return{bytes:0,kept:[],items:[]};}]));
 const pickup=createFleetCollectPickupV1({origin:"g1-m02",io,signing:signing("g1-m02"),now:()=>now,busy:()=>null,collectors,report:()=>{}});
 expect(await pickup.tick()).toBe(1);expect(ran).toEqual(["setup-folder"]);
 expect((await readFleetCollectResultV1(io,signing("g1-server"),request))?.classes.map(row=>row.class)).toEqual(["setup-folder"]);
});
