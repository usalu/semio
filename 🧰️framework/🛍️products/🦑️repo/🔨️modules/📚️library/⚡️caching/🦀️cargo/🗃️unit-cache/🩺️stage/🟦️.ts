import {closeSync,constants,fstatSync,lstatSync,openSync,writeSync} from "node:fs";
import {isAbsolute} from "node:path";
import schema from "./🔣️.json" with {type:"json"};

type Environment=Readonly<Record<string,string|undefined>>;
const stages=new Set<string>(schema.stages);
/** 🩺️ A best-effort stage trace to an explicitly named existing regular file; the path never reaches a child or key. */
export function createUnitStageTraceV1(environment:Environment,argv:readonly string[],write:(path:string,line:string)=>void=appendStageV1):Readonly<{environment:Environment;emit:(stage:string)=>void}>{
 const {[schema.environment]:path,...clean}=environment,at=argv.indexOf("--crate-name"),name=at<0?"":argv[at+1]??"",crate=/^[A-Za-z0-9_]{1,128}$/u.test(name)?name:"unknown",enabled=typeof path==="string"&&isAbsolute(path);
 return {environment:clean,emit:stage=>{if(enabled&&stages.has(stage))try{write(path,`[unit-stage] ${crate} ${stage}\n`);}catch{}}};
}
function appendStageV1(path:string,line:string):void{
 const before=lstatSync(path);if(!before.isFile()||before.isSymbolicLink())return;
 const fd=openSync(path,constants.O_WRONLY|constants.O_APPEND|(constants.O_NONBLOCK??0)|(constants.O_NOFOLLOW??0));
 try{const after=fstatSync(fd);if(after.isFile()&&after.dev===before.dev&&after.ino===before.ino)writeSync(fd,line);}finally{closeSync(fd);}
}
