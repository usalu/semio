/** ✋️ The declared holds: decision rows and brake rows checked against an independent Python model, the delivered data file against its schema, and the spawn-time read of a real checkout and machine identity. */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {machineStateDirectoryV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {BUILD_HOLD_NAMES_V1,BUILD_HOLDS_PROTOCOL_V1 as P,buildHoldFileOfV1,buildHoldMachineOfV1,buildHoldVerdictForRootV1,buildHoldVerdictV1,selfReinstallBrakeForRootV1,selfReinstallBrakeOwnedV1,selfReinstallBrakeV1,type BuildHoldNameV1} from "../🟦️.ts";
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

test("the verdicts and brakes equal the vectors and the independent Python model",()=>{
 vectors.verdicts.forEach((row,index)=>{expect(verdicts[index],row.name).toEqual(row.expected as typeof verdicts[number]);});
 vectors.brakes.forEach((row,index)=>{expect(brakes[index],row.name).toEqual(row.expected);expect(owned[index],row.name).toEqual(row.owned);});
 const python=spawnSync("python3",["-I",path("./🐍️.py"),path("./🔣️.json"),path("../🧬️schema/🔣️.json"),path("../../⌨️command/🛂️admission/🧬️schema/🔁️reinstall.json"),path("../🔣️holds.json")],{encoding:"utf8"});
 expect(python.status,python.stderr).toBe(0);
 expect(JSON.parse(python.stdout)).toEqual({verdicts,brakes,owned,delivered:summary,truncatedFree});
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
