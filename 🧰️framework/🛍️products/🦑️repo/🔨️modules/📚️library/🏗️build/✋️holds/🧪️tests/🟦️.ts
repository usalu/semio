/** ✋️ The declared holds: decision rows and brake rows checked against an independent Python model, the delivered data file against its schema, and the spawn-time read of a real checkout and machine identity. */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {machineStateDirectoryV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {BUILD_HOLD_NAMES_V1,BUILD_HOLDS_PROTOCOL_V1 as P,buildHoldFileOfV1,buildHoldMachineOfV1,buildHoldVerdictForRootV1,buildHoldVerdictV1,BUILD_INSTALLERS_V1,heldInstallerOfOutputV1,heldInstallersV1,refuseHeldInstallerV1,remoteOperationHoldEnvironmentV1,selfReinstallBrakeForRootV1,selfReinstallBrakeOwnedV1,selfReinstallBrakeV1,type BuildHoldNameV1} from "../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const path=(name:string)=>fileURLToPath(new URL(name,import.meta.url)),scratch:string[]=[];
const files=vectors.files as Record<string,string>,machines=vectors.machines as Record<string,string>;
const text=(table:Record<string,string>,key:string|null)=>key===null?undefined:table[key];
afterAll(()=>{for(const directory of scratch)rmSync(directory,{recursive:true,force:true});});

const verdicts=vectors.verdicts.map(row=>buildHoldVerdictV1({name:row.hold as BuildHoldNameV1,explicit:row.explicit,machine:buildHoldMachineOfV1(text(machines,row.machine)),file:buildHoldFileOfV1(text(files,row.file))}));
const brakes=vectors.brakes.map(row=>selfReinstallBrakeV1(row.held,row.environment));
const owned=brakes.map(selfReinstallBrakeOwnedV1);
const bytes=readFileSync(path("../🔣️holds.json")),delivered=buildHoldFileOfV1(bytes.toString("utf8"));
const summary=Object.fromEntries(BUILD_HOLD_NAMES_V1.map(name=>[name,{released:delivered.kind==="ok"?delivered.holds[name]?.released:undefined,fleet:buildHoldVerdictV1({name,explicit:false,machine:{kind:"origin",origin:"g1-m05"},file:delivered}),devCheckout:buildHoldVerdictV1({name,explicit:false,machine:{kind:"absent"},file:delivered})}]));
const truncatedFree=Array.from({length:bytes.toString("utf8").trimEnd().length&&Buffer.byteLength(bytes.toString("utf8").trimEnd())},(_,length)=>buildHoldFileOfV1(bytes.subarray(0,length).toString("utf8"))).reduce((sum,file)=>sum+BUILD_HOLD_NAMES_V1.filter(name=>!buildHoldVerdictV1({name,explicit:false,machine:{kind:"origin",origin:"g1-m05"},file}).held).length,0);

const rowsOf=(holds:string,machine:string|null)=>BUILD_HOLD_NAMES_V1.map(name=>({name,...buildHoldVerdictV1({name,explicit:false,machine:buildHoldMachineOfV1(text(machines,machine)),file:buildHoldFileOfV1(holds)}),reason:name==="self-reinstall"?"daemon-freeze" as const:"grant" as const}));
const refusals=vectors.installers.map(row=>Object.fromEntries(Object.entries(heldInstallersV1(rowsOf(row.holds,row.machine))).map(([install,line])=>[install,heldInstallerOfOutputV1(line)!.hold])));
const outputs=vectors.outputs.map(row=>heldInstallerOfOutputV1(row.output)??null);

test("a remote operation is refused exactly the declared installers its holds cover, as the independent model says (held, released, unrelated target)",()=>{
 vectors.installers.forEach((row,index)=>{expect(refusals[index],row.name).toEqual(row.expected as never);});
 vectors.outputs.forEach((row,index)=>{expect(outputs[index],row.name).toEqual(row.expected as never);});
 const held=vectors.installers[0]!,lines=heldInstallersV1(rowsOf(held.holds,held.machine));
 expect(lines.repo).toContain("installing repo is refused: the hold native");
 expect(lines.repo).toContain("die Installation von repo wird abgelehnt: die Sperre native");
 const environment={[BUILD_INSTALLERS_V1.marker]:JSON.stringify(lines)};
 for(const install of Object.keys(BUILD_INSTALLERS_V1.installers)){
  expect(()=>refuseHeldInstallerV1(install,environment),install).toThrow("[installer-held] "+install);
  expect(()=>refuseHeldInstallerV1(install,{}),"a person at the machine").not.toThrow();
 }
 expect(()=>refuseHeldInstallerV1("documentation",environment),"an unrelated target").not.toThrow();
});

test("the environment of a remote operation carries the refusals of its checkout and drops them once released",()=>{
 const root=mkdtempSync(join(tmpdir(),"held-installers-"));scratch.push(root);
 mkdirSync(join(root,...P.file.split("/").slice(0,-1)),{recursive:true});mkdirSync(join(root,...P.machineFile.slice(0,-1)),{recursive:true});writeFileSync(join(root,...P.machineFile),machines.m05!);
 writeFileSync(join(root,P.file),vectors.installers[0]!.holds);
 if(machineStateDirectoryV1()!==undefined)return;
 const held=remoteOperationHoldEnvironmentV1(root,{PATH:"p"});
 expect(Object.keys(JSON.parse(held[BUILD_INSTALLERS_V1.marker]!))).toEqual(["repo","fleet-host","worker-status"]);
 expect([held.PATH,held.SEMIO_REPO_SELF_REINSTALL,held.RUSTUP_AUTO_INSTALL,held.SEMIO_BUILD_WORKERS]).toEqual(["p","off","0","off"]);
 writeFileSync(join(root,P.file),vectors.installers[3]!.holds);
 expect(remoteOperationHoldEnvironmentV1(root,{PATH:"p",[BUILD_INSTALLERS_V1.marker]:"{}"})).toEqual({PATH:"p"});
});

test("every declared installer entry refuses before it changes anything",async()=>{
 const line="[installer-held] x native: refused",marked={[BUILD_INSTALLERS_V1.marker]:JSON.stringify({repo:line,"fleet-host":line,"worker-status":line})};
 const library=(relative:string)=>path("../../../../../../../../"+relative.split("#")[0]);
 const entries=Object.values(BUILD_INSTALLERS_V1.installers).flatMap(row=>row.entries);
 for(const entry of entries)expect(readFileSync(library(entry),"utf8"),entry).toContain(entry.includes("🚀️launcher")?BUILD_INSTALLERS_V1.marker:"refuseHeldInstallerV1(");
 const of=(suffix:string)=>library(entries.find(entry=>entry.endsWith(suffix))!);
 const destination=mkdtempSync(join(tmpdir(),"held-launcher-"));scratch.push(destination);
 const launcher=spawnSync(process.execPath,[of("#main"),destination],{env:{...process.env,...marked},encoding:"utf8",timeout:60000});
 expect(launcher.status).not.toBe(0);expect(launcher.stdout+launcher.stderr).toContain(line);
 const signing=spawnSync(process.execPath,[of("#sign"),"sign",join(destination,"absent")],{env:{...process.env,...marked},encoding:"utf8",timeout:60000});
 expect(signing.status).not.toBe(0);expect(signing.stdout+signing.stderr).toContain(line);
 const saved=process.env[BUILD_INSTALLERS_V1.marker];process.env[BUILD_INSTALLERS_V1.marker]=marked[BUILD_INSTALLERS_V1.marker];
 try{
  const {installNativeRepoV1}=await import(of("#installNativeRepoV1"));
  await expect(installNativeRepoV1({} as never)).rejects.toThrow(line);
  const {hostReadinessV1}=await import(of("#hostReadinessV1"));
  await expect(hostReadinessV1({environment:marked,home:destination})).rejects.toThrow(line);
  const {runWorkerStatusScriptV1}=await import(of("👷️worker-status/📜️script.ts#install")),said:string[]=[];
  for(const verb of ["install","rollback"])expect(await runWorkerStatusScriptV1([verb],new AbortController().signal,()=>{},(text:string)=>{said.push(text);},{...process.env,HOME:destination}),verb).toBe(1);
  expect(said).toEqual([line,line]);
 }finally{if(saved===undefined)delete process.env[BUILD_INSTALLERS_V1.marker];else process.env[BUILD_INSTALLERS_V1.marker]=saved;}
},120000);

test("the verdicts and brakes equal the vectors and the independent Python model",()=>{
 vectors.verdicts.forEach((row,index)=>{expect(verdicts[index],row.name).toEqual(row.expected as typeof verdicts[number]);});
 vectors.brakes.forEach((row,index)=>{expect(brakes[index],row.name).toEqual(row.expected);expect(owned[index],row.name).toEqual(row.owned);});
 const python=spawnSync("python3",["-I",path("./🐍️.py"),path("./🔣️.json"),path("../🧬️schema/🔣️.json"),path("../../⌨️command/🛂️admission/🧬️schema/🔁️reinstall.json"),path("../🔣️holds.json")],{encoding:"utf8"});
 expect(python.status,python.stderr).toBe(0);
 expect(JSON.parse(python.stdout)).toEqual({refusals,outputs,verdicts,brakes,owned,delivered:summary,truncatedFree});
});

test("the delivered hold file is valid, holds every hold on every fleet origin and releases none",()=>{
 expect(summary).toEqual(vectors.delivered as typeof summary);
 expect(P.file.endsWith("✋️holds/🔣️holds.json")).toBe(true);
 expect(join(dirname(path("../🟦️.ts")))).toEndWith(dirname(P.file));
});

test("no truncated copy of the delivered hold file releases anything",()=>{
 expect(truncatedFree).toBe(0);
});

test("a file over the declared size is invalid",()=>{
 expect(buildHoldFileOfV1(`{"version":1,"holds":{}}${" ".repeat(P.maximumBytes)}`).kind).toBe("invalid");
});

test.skipIf(machineStateDirectoryV1()!==undefined)("a spawn reads the hold file and machine.json of the checkout at that moment",()=>{
 const root=mkdtempSync(join(tmpdir(),"build-holds-"));scratch.push(root);
 const write=(relative:string,content:string)=>{const file=join(root,relative);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,content);};
 const environment={PATH:"/bin"};
 expect(buildHoldVerdictForRootV1(root,"self-reinstall")).toEqual({held:false,code:"not-fleet"});
 expect(selfReinstallBrakeForRootV1(root,environment)).toEqual(environment);
 write(join(...P.machineFile),machines.m07!);
 expect(buildHoldVerdictForRootV1(root,"self-reinstall")).toEqual({held:true,code:"file-missing"});
 write(P.file,files.held!);
 const braked=selfReinstallBrakeForRootV1(root,environment);
 expect(braked).toEqual({PATH:"/bin",SEMIO_REPO_SELF_REINSTALL:"off",[P.brakeMarker]:"self-reinstall"});
 expect(buildHoldVerdictForRootV1(root,"self-reinstall",true)).toEqual({held:false,code:"explicit"});
 write(P.file,files.released!.replace("g1-m05","g1-m07"));
 expect(selfReinstallBrakeForRootV1(root,braked)).toEqual(environment);
 write(P.file,files.broken!);
 expect(buildHoldVerdictForRootV1(root,"self-reinstall")).toEqual({held:true,code:"file-invalid"});
});
