import type {Readable} from "node:stream";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const maximumLineBytes=schema.definitions.Protocol.const.maximumInputBytes;
const maximumExecutables=schema.definitions.Receipt.properties.executables.maxItems;
const maximumDiagnostics=200,maximumDiagnosticBytes=65536;

/** 📥️ Captures Cargo's executable records and bounded diagnostics without weakening later receipt checks. */
export async function captureSchedulerOutputV1(stdout:Readable,stderr:Readable):Promise<Readonly<{executables:Map<string,string>;diagnostics:string;executableLimitExceeded:boolean}>>{
 const executables=new Map<string,string>(),diagnostics:string[]=[];let diagnosticBytes=0,executableLimitExceeded=false;
 const diagnostic=(line:string)=>{if(diagnostics.length>=maximumDiagnostics||diagnosticBytes>=maximumDiagnosticBytes)return;const bytes=Buffer.from(line);const selected=bytes.subarray(0,maximumDiagnosticBytes-diagnosticBytes);diagnostics.push(selected.toString("utf8"));diagnosticBytes+=selected.length;};
 const record=(line:string)=>{let value:unknown;try{value=JSON.parse(line);}catch{diagnostic(line);return;}if(typeof value!=="object"||value===null)return;const row=value as {reason?:unknown;executable?:unknown;target?:{name?:unknown}};if(row.reason!=="compiler-artifact"||typeof row.executable!=="string")return;const name=row.target?.name;if(typeof name!=="string"||!name||!row.executable){executableLimitExceeded=true;return;}if(!executables.has(name)&&executables.size>=maximumExecutables){executableLimitExceeded=true;return;}if(executables.has(name)&&executables.get(name)!==row.executable){executableLimitExceeded=true;return;}executables.set(name,row.executable);};
 const consume=async(stream:Readable,accept:(line:string)=>void)=>{let pending=Buffer.alloc(0);for await(const chunk of stream){const bytes=Buffer.isBuffer(chunk)?chunk:Buffer.from(chunk);let start=0;for(let i=0;i<bytes.length;i++)if(bytes[i]===10){const part=bytes.subarray(start,i);if(pending.length+part.length>maximumLineBytes)throw Error("Scheduler output line exceeds its bound");const line=Buffer.concat([pending,part]).toString("utf8").replace(/\r$/u,"");accept(line);pending=Buffer.alloc(0);start=i+1;}const part=bytes.subarray(start);if(pending.length+part.length>maximumLineBytes)throw Error("Scheduler output line exceeds its bound");pending=Buffer.concat([pending,part]);}if(pending.length)accept(pending.toString("utf8"));};
 await Promise.all([consume(stdout,record),consume(stderr,diagnostic)]);
 return{executables,diagnostics:diagnostics.join("\n"),executableLimitExceeded};
}
