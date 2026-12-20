import {isAbsolute} from "node:path";
import {boundedLinesV1} from "../../../../../📥️capture/📄️lines/🟦️.ts";
import receipt from "../🧬️schema/🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Protocol.const,limits=receipt.definitions.Receipt.properties.executables;

/** 📥️ Captures bounded Cargo records while both caller-owned pipes are drained. */
export async function captureSchedulerOutputV1(stdout:AsyncIterable<Buffer>,stderr:AsyncIterable<Buffer>):Promise<Readonly<{executables:ReadonlyMap<string,string>;diagnostics:string;executableLimitExceeded:boolean}>>{
 const executables=new Map<string,string>(),diagnostics:string[]=[];let characters=0,executableLimitExceeded=false;
 const diagnostic=(line:string)=>{if(diagnostics.length>=policy.maximumDiagnosticLines||characters>=policy.maximumDiagnosticCharacters)return;const value=line.slice(0,policy.maximumDiagnosticCharacters-characters);diagnostics.push(value);characters+=value.length+1;};
 const lines=async function*(input:AsyncIterable<Buffer>){let last=-1;for await(const part of input){if(part.length)last=part[part.length-1]!;yield part;}if(last!==-1&&last!==10)yield Buffer.from("\n");};
 const readOut=async()=>{for await(const line of boundedLinesV1(lines(stdout),policy)){
  let value:unknown;try{value=JSON.parse(line);}catch{diagnostic(line);continue;}
  if(!value||typeof value!=="object")continue;const row=value as {reason?:unknown;target?:{name?:unknown};executable?:unknown};
  if(row.reason!=="compiler-artifact"||row.executable===null||row.executable===undefined)continue;
  const name=row.target?.name,path=row.executable;
  if(typeof name!=="string"||name.length<1||name.length>limits.items.properties.name.maxLength||typeof path!=="string"||path.length<1||path.length>limits.items.properties.path.maxLength||!isAbsolute(path)||name.includes("\0")||path.includes("\0")){executableLimitExceeded=true;continue;}
  const prior=executables.get(name);if(prior!==undefined&&prior!==path||prior===undefined&&executables.size>=limits.maxItems){executableLimitExceeded=true;continue;}executables.set(name,path);
 }};
 const readErr=async()=>{for await(const line of boundedLinesV1(lines(stderr),policy))diagnostic(line);};
 await Promise.all([readOut(),readErr()]);return {executables,diagnostics:diagnostics.join("\n"),executableLimitExceeded};
}
