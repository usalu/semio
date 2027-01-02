import {createHash} from "node:crypto";
import {constants,closeSync,fstatSync,lstatSync,openSync,readdirSync} from "node:fs";
import {isAbsolute,join,resolve} from "node:path";
import schema from "./🔣️schema.json" with {type:"json"};
import commandSchema from "../🧬️schema/🔣️.json" with {type:"json"};

export type PersistentFundedRetirementRosterV1=readonly Readonly<{name:string;kind:"file"|"directory";device:string;inode:string;mode:number}>[];
const protocol=schema.definitions.Protocol.const,order=["fixed.dmg","image.json",commandSchema.definitions.FundedStageReceiptProtocol.const.filename,commandSchema.definitions.ImageCustodyRecordProtocol.const.filename,"m",""] as const;

/** 📏️ Checks every original and quarantine path before any retirement transition. */
export function requirePersistentFundedRetirementProjectedPathsV1(directory:string,names:readonly string[]):void{
 if(!isAbsolute(directory)||resolve(directory)!==directory||names.some(name=>!order.includes(name as typeof order[number]))||new Set(names).size!==names.length)throw Error("Exact funded retirement paths required");
 for(const path of [directory,directory+protocol.recordSuffix,directory+protocol.pendingSuffix,directory+protocol.quarantineSuffix,...names.map(name=>name?join(directory+protocol.quarantineSuffix,name):directory+protocol.quarantineSuffix)])if(path.length>256)throw Error("Funded retirement path exceeds limit");
}

function persistentFundedRetirementFirstV1(directory:string):"record"|"pending"|"quarantine"|undefined{
 requirePersistentFundedRetirementProjectedPathsV1(directory,[]);
 for(const [kind,suffix] of [["record",protocol.recordSuffix],["pending",protocol.pendingSuffix],["quarantine",protocol.quarantineSuffix]] as const)if(lstatSync(directory+suffix,{throwIfNoEntry:false})!==undefined)return kind;
 return undefined;
}

/** 🔎️ Routes only actual funded-retirement sidecars to their authoritative recovery owner. */
export function persistentFundedRetirementPendingV1(directory:string):boolean{
 return persistentFundedRetirementFirstV1(directory)!==undefined;
}

/** 🔒️ Refuses opening an image with an unfinished funded retirement. */
export function requirePersistentFundedRetirementSettledV1(directory:string):void{
 const sidecar=persistentFundedRetirementFirstV1(directory);
 if(sidecar===undefined)return;
 const childIdentity=createHash("sha256").update("semio.native-retirement.child.v1\0"+directory).digest("hex");
 const cause=Object.freeze({version:1,purpose:"native-funded-retirement-unsettled",childIdentity,sidecar});
 const error=new Error("Unsettled funded retirement retained",{cause});
 error.stack=error.name+": "+error.message;
 throw error;
}

/** 📋️ Captures only the exact physical detached capsule and its empty mount. */
export function capturePersistentFundedRetirementRosterV1(directory:string):PersistentFundedRetirementRosterV1{
 if(!isAbsolute(directory)||resolve(directory)!==directory)throw Error("Canonical funded capsule required");
 const names=readdirSync(directory).sort(),allowed=new Set(order.filter(Boolean));if(names.some(name=>!allowed.has(name as typeof order[number])))throw Error("Unknown funded capsule entry");
 const rows:PersistentFundedRetirementRosterV1[number][]=[];
 for(const name of ["",...names]){
  const path=name?join(directory,name):directory,expected=name===""||name==="m"?"directory":"file",before=lstatSync(path,{bigint:true});if(before.isSymbolicLink()||(expected==="file"?!before.isFile()||before.nlink!==1n:!before.isDirectory()))throw Error("Exact physical funded entry required");
  const fd=openSync(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0));try{const held=fstatSync(fd,{bigint:true}),after=lstatSync(path,{bigint:true});if(held.dev!==before.dev||held.ino!==before.ino||held.mode!==before.mode||after.dev!==before.dev||after.ino!==before.ino||after.mode!==before.mode)throw Error("Funded entry changed");if(name==="m"&&readdirSync(path).length)throw Error("Funded mount is not empty");}finally{closeSync(fd);}
  rows.push(Object.freeze({name,kind:expected,device:String(before.dev),inode:String(before.ino),mode:Number(before.mode)}));
 }
 if(JSON.stringify(readdirSync(directory).sort())!==JSON.stringify(names)||rows.some(row=>row.device!==rows[0]!.device))throw Error("Funded capsule changed or crosses devices");return Object.freeze(rows);
}

/** 🧭️ Selects the next entry only for an exact previously captured deletion prefix. */
export function classifyPersistentFundedRetirementRosterV1(original:PersistentFundedRetirementRosterV1,actual:PersistentFundedRetirementRosterV1,_claim=false):string{
 const byName=new Map(original.map(row=>[row.name,row]));if(byName.size!==original.length||!["","m","fixed.dmg","image.json"].every(name=>byName.has(name))||original.some(row=>!order.includes(row.name as typeof order[number])||row.kind!==(row.name===""||row.name==="m"?"directory":"file")))return "refuse";
 const sequence=order.filter(name=>byName.has(name)),current=new Map(actual.map(row=>[row.name,row]));if(current.size!==actual.length)return "refuse";
 for(let removed=0;removed<=sequence.length;removed++){
  const left=sequence.slice(removed);if(left.length!==actual.length||left.some(name=>{const a=current.get(name),b=byName.get(name)!;return !a||a.name!==b.name||a.kind!==b.kind||a.device!==b.device||a.inode!==b.inode||a.mode!==b.mode;}))continue;
  return left[0]??"done";
 }
 return "refuse";
}

/** 🔎️ Checks an already captured canonical disk-image and mount inventory; this observation does not issue detach custody. */
export function matchesFundedReattachInventoryV1(rows:readonly Readonly<{image:string;devices:readonly string[];mounts:readonly string[]}>[],mounts:readonly string[],image:string,mount:string):boolean{
 const canonical=(path:string)=>isAbsolute(path)&&resolve(path)===path;
 if(!canonical(image)||!canonical(mount)||rows.some(row=>!canonical(row.image)||row.mounts.some(path=>!canonical(path)))||mounts.some(path=>!canonical(path)))return false;
 const selected=rows.filter(row=>row.image===image);if(selected.length!==1)return false;
 const row=selected[0]!;if(row.devices.length!==1||!/^\/dev\/disk[0-9]+$/u.test(row.devices[0]!)||row.mounts.length!==1||row.mounts[0]!==mount)return false;
 if(mounts.filter(path=>path===mount).length!==1||mounts.some(path=>path.startsWith(mount+"/")))return false;
 return !rows.some(other=>other!==row&&(other.devices.includes(row.devices[0]!)||other.mounts.some(path=>path===mount||path.startsWith(mount+"/"))));
}
