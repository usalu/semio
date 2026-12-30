import {lstatSync,readFileSync,readdirSync} from "node:fs";
import {basename,dirname,join} from "node:path";
import {lanePathsV1,laneRestartHeldV1,readLaneV1,removeLaneV1} from "../../🧵️lane/🟦️.ts";
import {laneHeldByBuildV1,type LaneBusyPortsV1} from "../../🧵️lane/🛡️busy/🟦️.ts";
import {retainRemovedLaneV1} from "../../🧵️lane/📤️retention/🟦️.ts";
import {processAliveV1} from "../../🔒️lock/🟦️.ts";
import {parseProcessIdentityV1} from "../../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {compilerActiveInLaneV1} from "../🛡️compilers/🟦️.ts";

type PortsV1=Readonly<{busy?:LaneBusyPortsV1;compiler?:(store:string,id:string)=>boolean}>;
/** 🎯️ Selects exactly one recorded lane. Preview is advisory; removal rechecks the same identity and guards under its collection claim. */
export function selectedLaneV1(root:string,id:string,remove:boolean,ports:PortsV1={}):Readonly<{lane:string;status:"eligible"|"held"|"removed"|"unavailable"}>{
 const paths=lanePathsV1(root,id),result=(status:"eligible"|"held"|"removed"|"unavailable")=>({lane:id,status});
 const valid=()=>{try{if(basename(root)!=="u")return false;for(const path of [root,dirname(paths.base),paths.base,paths.live]){const s=lstatSync(path);if(!s.isDirectory()||s.isSymbolicLink())return false;}const base=lstatSync(paths.base),parent=lstatSync(dirname(paths.base)),metadata=lstatSync(paths.metadata),record=readLaneV1(root,id);return base.dev===parent.dev&&metadata.isFile()&&!metadata.isSymbolicLink()&&record?.version===1&&record.id===id&&typeof record.createdMs==="number"&&Number.isFinite(record.createdMs)&&(record.holdUntilMs===undefined||typeof record.holdUntilMs==="number"&&Number.isFinite(record.holdUntilMs));}catch{return false;}};
 if(!valid())return result("unavailable");
 const identity=lstatSync(paths.base),same=()=>{try{const current=lstatSync(paths.base);return valid()&&current.dev===identity.dev&&current.ino===identity.ino;}catch{return false;}};
 const holders=()=>readdirSync(paths.live).some(name=>{try{const file=join(paths.live,name),stat=lstatSync(file);if(!stat.isFile()||stat.isSymbolicLink())return true;const identity=parseProcessIdentityV1(JSON.parse(readFileSync(file,"utf8")));return identity===undefined||identity.startMs===0||processAliveV1(identity);}catch{return true;}});
 const active=()=>{try{return !same()||holders()||laneRestartHeldV1(root,id,Date.now())||laneHeldByBuildV1(paths.base,ports.busy)!==undefined||(ports.compiler??compilerActiveInLaneV1)(dirname(root),id);}catch{return true;}};
 if(!remove)return result(active()?"held":"eligible");
 if(active())return result("held");
 const removed=removeLaneV1(root,id,"lane",Date.now(),()=>!active()&&retainRemovedLaneV1(paths).length===0,ports.busy);
 return result(removed?"removed":"held");
}
/** 🧭️ Parses the exact-lane operator without allowing malformed selectors to fall through to broad collection. */
export function selectedLaneArgumentsV1(args:readonly string[]):string|undefined{
 if(!args.some(arg=>arg==="--lane"||arg.startsWith("--lane=")))return undefined;
 if(args.length!==4||args.filter(arg=>arg==="--root").length!==1||args.filter(arg=>arg==="--lane").length!==1)throw Error("Exact lane requires --root <dir> --lane <id> only");
 const ri=args.indexOf("--root"),li=args.indexOf("--lane"),root=args[ri+1],id=args[li+1];
 if(ri%2!==0||li%2!==0||!root||root.startsWith("--")||!id||! /^[a-z0-9]{1,12}$/u.test(id))throw Error("Invalid exact lane selection");
 return id;
}
