import {createHash,randomBytes} from "node:crypto";
import {mkdir,readFile,rename,rm,writeFile} from "node:fs/promises";
import {dirname} from "node:path";
import {machinePathV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {MCP_MANIFEST_REL} from "../../🏗️staging/🟦️.ts";
import type {McpFinishedPreparationV1} from "../flight.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export type McpFinishedRecordV1=Readonly<{version:1;key:string;program:string}>;

/** 📖️ Reads one closed record; anything else is no record, so the program is built. */
export function parseMcpFinishedRecordV1(text:string):McpFinishedRecordV1|undefined{
 const digest=new RegExp(schema.definitions.Digest.pattern,"u");
 try{
  const row=JSON.parse(text);
  return row!==null&&typeof row==="object"&&Object.keys(row).sort().join(",")==="key,program,version"&&row.version===1&&typeof row.key==="string"&&digest.test(row.key)&&typeof row.program==="string"&&digest.test(row.program)?Object.freeze({version:1,key:row.key,program:row.program}):undefined;
 }catch{return undefined;}
}

/** 📂️ The local record of one manifest and mode. */
export const mcpFinishedRecordPathV1=(workspace:string,manifest:string,mode:string):string=>machinePathV1(workspace,schema.definitions.Protocol.const.directory,createHash("sha256").update(JSON.stringify([manifest,mode])).digest("hex").slice(0,20)+".json");

/** 🧠️ Remembers which inputs the published program was built from, by the digests of both: a start with equal inputs builds nothing, and an absent, damaged or foreign program is built as before. `built` takes the bytes the compiler delivered to this process, so a program that another build published meanwhile is never credited with these inputs. */
export function createMcpFinishedPreparationV1(workspace:string,manifest:string,mode:string,published:()=>Promise<string|undefined>,progress:(line:string)=>void):McpFinishedPreparationV1&Readonly<{built:(program:string)=>void}>{
 const path=mcpFinishedRecordPathV1(workspace,manifest,mode);
 let program:string|undefined;
 return Object.freeze({
  built:(digest:string)=>{program=digest;},
  holds:async(key:string)=>{
   const record=parseMcpFinishedRecordV1(await readFile(path,"utf8").catch(()=>""));
   return record?.key===key&&await published()===record.program;
  },
  keep:async(key:string)=>{
   if(program===undefined)return;
   const temporary=path+"."+randomBytes(4).toString("hex");
   try{await mkdir(dirname(path),{recursive:true});await writeFile(temporary,JSON.stringify({version:1,key,program})+"\n");await rename(temporary,path);}
   catch(error){await rm(temporary,{force:true}).catch(()=>{});const cause=error instanceof Error?error.message:String(error);progress(`[semio-os-mcp] the finished preparation was not remembered, the next start builds again: ${cause} / die fertige Vorbereitung wurde nicht gemerkt, der nächste Start baut erneut: ${cause}`);}
  },
 });
}

/** 🔏️ The digest of the program that is published now, admitted by its own publication check; none when it cannot be admitted. */
export async function publishedMcpDigestV1(workspace:string,mode:"prototype"|"release",invocation:ScriptInvocation,control:ResourceLeaseControl):Promise<string|undefined>{
 const [{withAdmittedPublishedCargoExecutableV1},{MCP_BINARY_NAME}]=await Promise.all([import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🦀️cargo/🟦️.ts"),import("../../../📦️binary/🟦️.ts")]);
 let digest:string|undefined;
 try{await withAdmittedPublishedCargoExecutableV1(MCP_MANIFEST_REL,MCP_BINARY_NAME+(process.platform==="win32"?".exe":""),workspace,mode,invocation,control,async artifact=>{digest=artifact.receipt.digest;});return digest;}
 catch{control.signal?.throwIfAborted();return undefined;}
}
