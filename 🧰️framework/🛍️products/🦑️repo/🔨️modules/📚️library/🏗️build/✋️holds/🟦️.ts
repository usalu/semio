import {closeSync,fstatSync,openSync,readSync} from "node:fs";
import {join} from "node:path";
import {machinePathV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {compileJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import reinstall from "../⌨️command/🛂️admission/🧬️schema/🔁️reinstall.json" with {type:"json"};

/** ✋️ Where the holds live and how a machine names its fleet origin. @see ./🧬️schema/🔣️.json `Protocol` */
export const BUILD_HOLDS_PROTOCOL_V1=schema.definitions.Protocol.const;
const P=BUILD_HOLDS_PROTOCOL_V1;

/** 🗂️ The closed hold names. @see ./🧬️schema/🔣️.json `HoldName` */
export const BUILD_HOLD_NAMES_V1=schema.definitions.HoldName.enum as readonly BuildHoldNameV1[];

/** 🗣️ The reasons and file problems of a hold in English and German. @see ./🧬️schema/🔣️.json `Texts` */
export const BUILD_HOLD_TEXTS_V1=schema.definitions.Texts.const;

/** 🏷️ What a hold stops. @see ./🧬️schema/🔣️.json `HoldName` */
export type BuildHoldNameV1="self-reinstall"|"fleet-host"|"worker-status"|"native";

/** 🧾️ The verdict code of one decision. @see ./🧬️schema/🔣️.json `Code` */
export type BuildHoldCodeV1="explicit"|"not-fleet"|"file-missing"|"file-invalid"|"not-declared"|"origin-unknown"|"released"|"held";

/** 📄️ The hold file as read: missing, invalid (with the first problem) or its declared holds. */
export type BuildHoldFileV1=Readonly<{kind:"missing"}|{kind:"invalid";detail:string}|{kind:"ok";holds:Readonly<Partial<Record<BuildHoldNameV1,Readonly<{reason:string;released:readonly string[]}>>>>}>;

/** 🪪️ The machine as read: no fleet machine (no `machine.json`), a fleet machine whose origin is unreadable, or its origin. */
export type BuildHoldMachineV1=Readonly<{kind:"absent"}|{kind:"invalid"}|{kind:"origin";origin:string}>;

/** ⚖️ Whether an action is held, and why. */
export type BuildHoldVerdictV1=Readonly<{held:boolean;code:BuildHoldCodeV1}>;

const shape=compileJsonSchemaSubset(schema,schema),origin=compileJsonSchemaSubset({$ref:"#/definitions/Origin"},schema);

/** 🧮️ The one rule of a hold, in the order of `Code`: a person's explicit command and a machine outside the fleet are free; a missing or invalid file holds; a hold without an entry is free; an unreadable origin holds; a released origin is free; every other fleet origin is held. Twin of `decide` in `./🦀️.rs`; oracle `./🧪️tests/🐍️.py`. */
export function buildHoldVerdictV1(input:Readonly<{name:BuildHoldNameV1;explicit:boolean;machine:BuildHoldMachineV1;file:BuildHoldFileV1}>):BuildHoldVerdictV1{
 const verdict=(held:boolean,code:BuildHoldCodeV1):BuildHoldVerdictV1=>({held,code});
 if(input.explicit)return verdict(false,"explicit");
 if(input.machine.kind==="absent")return verdict(false,"not-fleet");
 if(input.file.kind==="missing")return verdict(true,"file-missing");
 if(input.file.kind==="invalid")return verdict(true,"file-invalid");
 const hold=input.file.holds[input.name];
 if(hold===undefined)return verdict(false,"not-declared");
 if(input.machine.kind==="invalid")return verdict(true,"origin-unknown");
 return hold.released.includes(input.machine.origin)?verdict(false,"released"):verdict(true,"held");
}

/** 🧪️ Classifies the text of a hold file (`undefined` when there is none): its bytes over `maximumBytes`, a parse failure or a schema violation is invalid. */
export function buildHoldFileOfV1(text:string|undefined):BuildHoldFileV1{
 if(text===undefined)return{kind:"missing"};
 if(Buffer.byteLength(text,"utf8")>P.maximumBytes)return{kind:"invalid",detail:`over ${P.maximumBytes} bytes`};
 let value:unknown;
 try{value=JSON.parse(text);}catch(error){return{kind:"invalid",detail:(error as Error).message};}
 const errors=shape.validate(value);
 return errors.length?{kind:"invalid",detail:errors[0]!}:{kind:"ok",holds:(value as {holds:Extract<BuildHoldFileV1,{kind:"ok"}>["holds"]}).holds};
}

/** 🪪️ Classifies the text of `machine.json` (`undefined` when there is none): a fleet machine names a valid `originId`, anything else in the file is an unreadable origin. */
export function buildHoldMachineOfV1(text:string|undefined):BuildHoldMachineV1{
 if(text===undefined)return{kind:"absent"};
 try{
  const value=(JSON.parse(text) as Record<string,unknown>|null)?.[P.originField];
  return typeof value==="string"&&!origin.validate(value).length?{kind:"origin",origin:value}:{kind:"invalid"};
 }catch{return{kind:"invalid"};}
}

function readBounded(path:string,maximum:number):string|undefined{
 let descriptor:number;
 try{descriptor=openSync(path,"r");}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;return"\u0000";}
 try{
  const size=Math.min(fstatSync(descriptor).size,maximum+1),buffer=Buffer.alloc(size);
  let read=0;while(read<size){const count=readSync(descriptor,buffer,read,size-read,read);if(count===0)break;read+=count;}
  return buffer.subarray(0,read).toString("utf8");
 }catch{return"\u0000";}finally{closeSync(descriptor);}
}

/** 📖️ Reads the hold file of the checkout at `root` and this machine's identity (`machine.json` through the machine state), synchronously and bounded, and decides one hold. */
export function buildHoldVerdictForRootV1(root:string,name:BuildHoldNameV1,explicit:boolean=false):BuildHoldVerdictV1{
 const machine=buildHoldMachineOfV1(readBounded(machinePathV1(root,...P.machineFile),P.machineMaximumBytes));
 if(explicit||machine.kind==="absent")return buildHoldVerdictV1({name,explicit,machine,file:{kind:"missing"}});
 return buildHoldVerdictV1({name,explicit,machine,file:buildHoldFileOfV1(readBounded(join(root,P.file),P.maximumBytes))});
}

/** 🧷️ One hold as read now: its verdict, the declared reason and, for an invalid file, the first problem. */
export type BuildHoldRowV1=BuildHoldVerdictV1&Readonly<{name:BuildHoldNameV1;reason:keyof typeof BUILD_HOLD_TEXTS_V1.en.reasons|null;detail:string|null}>;

/** 📚️ Reads `machine.json` and the hold file of the checkout at `root` once and decides every named hold from that one snapshot, for an automatic action (never a person's command). */
export function buildHoldRowsForRootV1(root:string,names:readonly BuildHoldNameV1[]):readonly BuildHoldRowV1[]{
 const machine=buildHoldMachineOfV1(readBounded(machinePathV1(root,...P.machineFile),P.machineMaximumBytes));
 const file=machine.kind==="absent"?{kind:"missing"} as const:buildHoldFileOfV1(readBounded(join(root,P.file),P.maximumBytes));
 return names.map(name=>({name,...buildHoldVerdictV1({name,explicit:false,machine,file}),reason:(file.kind==="ok"?file.holds[name]?.reason??null:null) as BuildHoldRowV1["reason"],detail:file.kind==="invalid"?file.detail:null}));
}

/** 🧯️ The environment of a child after the self-reinstall brake: a held machine sets the opt-out of the stale-binary heal (`optOut`=`optOutValue` of the reinstall policy, the one switch every installed `repo` honours) with the marker `brakeMarker`, unless the opt-out is already set without the marker (then it is the operator's and stays as it is); a free machine removes the opt-out only when the marker says the brake set it. Every other variable is kept. Oracle `./🧪️tests/🐍️.py`. */
export function selfReinstallBrakeV1(held:boolean,environment:Readonly<Record<string,string|undefined>>):Record<string,string|undefined>{
 const next={...environment},marked=next[P.brakeMarker]!==undefined;
 if(held){
  if(next[reinstall.optOut]===reinstall.optOutValue&&!marked)return next;
  next[reinstall.optOut]=reinstall.optOutValue;next[P.brakeMarker]="self-reinstall";
  return next;
 }
 if(marked){delete next[reinstall.optOut];delete next[P.brakeMarker];}
 return next;
}

/** 🏷️ The variables of an environment that the brake owns: the opt-out and the marker while the marker is set, none otherwise (an operator's own opt-out is not the brake's). A digest of a launch that must not change when a hold is set or released leaves exactly these out. */
export function selfReinstallBrakeOwnedV1(environment:Readonly<Record<string,string|undefined>>):readonly string[]{
 return environment[P.brakeMarker]===undefined?[]:[reinstall.optOut,P.brakeMarker];
}

/** 🧯️ The brake applied at spawn time: reads the hold of `self-reinstall` for the checkout at `root` now and returns the child's environment. */
export function selfReinstallBrakeForRootV1(root:string,environment:Readonly<Record<string,string|undefined>>):Record<string,string|undefined>{
 return selfReinstallBrakeV1(buildHoldVerdictForRootV1(root,"self-reinstall").held,environment);
}

/** 🚫️ The declared installers of the native `repo`, the fleet host and the worker status app. @see ./🧬️schema/🔣️.json `Installers` */
export const BUILD_INSTALLERS_V1=schema.definitions.Installers.const;
const installers=BUILD_INSTALLERS_V1.installers as Readonly<Record<string,Readonly<{holds:readonly string[]}>>>;

/** 🧾️ What a remote operation may not install under these hold rows: per installer the refusal line naming the first of its holds that is held. Twin of the oracle `./🧪️tests/🐍️.py`. */
export function heldInstallersV1(rows:readonly Readonly<{name:BuildHoldNameV1;held:boolean;reason:BuildHoldRowV1["reason"]}>[]):Readonly<Record<string,string>>{
 return Object.fromEntries(Object.entries(installers).flatMap(([install,{holds}])=>{
  const row=holds.map(name=>rows.find(item=>item.name===name&&item.held)).find(item=>item!==undefined);
  if(row===undefined)return[];
  const text=(language:"en"|"de"):string=>BUILD_INSTALLERS_V1.texts[language].replace("{install}",install).replace("{hold}",row.name).replace("{reason}",row.reason===null?row.name:(BUILD_HOLD_TEXTS_V1[language].reasons as Readonly<Record<string,string>>)[row.reason]??row.reason);
  return[[install,`${BUILD_INSTALLERS_V1.prefix} ${install} ${row.name}: ${text("en")} / ${text("de")}`]];
 }));
}

/** 🧯️ The environment of a remote operation on the checkout at `root`: what the holds keep it from installing travels in the marker the installers read (an inherited marker never survives), no `repo` it runs replaces itself, no `rustup` installs a toolchain under a held native stage and no persistent worker, which would not see the marker, runs its tasks. A person's own command has no marker. */
export function remoteOperationHoldEnvironmentV1(root:string,environment:Readonly<Record<string,string|undefined>>):Record<string,string|undefined>{
 const rows=buildHoldRowsForRootV1(root,BUILD_HOLD_NAMES_V1),held=heldInstallersV1(rows),{[BUILD_INSTALLERS_V1.marker]:_inherited,...next}={...environment};
 if(Object.keys(held).length===0)return next;
 const native=rows.some(row=>row.name==="native"&&row.held),braked=selfReinstallBrakeV1(native||rows.some(row=>row.name==="self-reinstall"&&row.held),next);
 return{...braked,...native?{RUSTUP_AUTO_INSTALL:"0"}:{},SEMIO_BUILD_WORKERS:"off",[BUILD_INSTALLERS_V1.marker]:JSON.stringify(held)};
}

/** ⛔️ Every declared installer calls this before it changes the machine: inside a remote operation that the holds keep from installing `install` it throws the refusal line. */
export function refuseHeldInstallerV1(install:string,environment:Readonly<Record<string,string|undefined>>=process.env):void{
 const marked=environment[BUILD_INSTALLERS_V1.marker];
 if(marked===undefined)return;
 const line=(JSON.parse(marked) as Readonly<Record<string,string>>)[install];
 if(line!==undefined)throw Error(line);
}

/** 🔎️ The refusal of a held installer in the output of an operation, `undefined` without one. */
export function heldInstallerOfOutputV1(output:string):Readonly<{install:string;hold:string}>|undefined{
 const found=output.split("\n").map(line=>{const at=line.indexOf(BUILD_INSTALLERS_V1.prefix+" ");return at<0?null:/^ (\S+) ([a-z-]+): /u.exec(line.slice(at+BUILD_INSTALLERS_V1.prefix.length));}).find(match=>match!==null&&match!==undefined);
 return found?{install:found[1]!,hold:found[2]!}:undefined;
}
