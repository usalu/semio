import {homedir,tmpdir} from "node:os";
import {bindCatalogV1,handleTextV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import {formatDiskBytesV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/💽️disk/🟦️.ts";
import {freeSpaceSyncV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🆓️free-space/🟦️.ts";
import {volumeMountOfV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🆓️free-space/💽️disk-full/🟦️.ts";
import {consumersOfV1,inodeCensusV1,type DiskConsumerV1,type DiskFactsV1,type DiskLanguageV1,type DiskWriterV1} from "../🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const P=schema.definitions.Policy.const;
/** 🩺️ The authored tuning of the diagnostic: the default and the maximum deadline, the consumers it names and the bound of the optional inode census.
 * @see ./🧬️schema/🔣️.json */
export const DISK_DIAGNOSTIC_POLICY_V1=P;
/** 🗣️ The bilingual catalog of the diagnostic. */
export const DISK_DIAGNOSTIC_TEXTS_V1=bindCatalogV1("disk-diagnostic",schema.definitions.Messages.const);
const say=(key:string,language:"en"|"de",values:Record<string,string|number>={})=>handleTextV1(DISK_DIAGNOSTIC_TEXTS_V1,key,language,values);

/** 🩺️ What the diagnostic found: the volume (`null` when it cannot be measured), the largest consumers with the command that frees each, how many writers it measured of how many are registered, the writers its deadline cut short (`skipped`, never guessed) and, when asked, who holds the most inodes. */
export type DiskDiagnosticV1=Readonly<{version:1;volume:Readonly<{partition:string;totalBytes:number;freeBytes:number;usedPercent:number}>|null;consumers:readonly DiskConsumerV1[];measured:number;total:number;skipped:readonly string[];cut:boolean;deadlineMilliseconds:number;writerMilliseconds:number;census:readonly Readonly<{root:string;entries:number;partial:boolean}>[]}>;

/** 🩺️ Reads the disk state of a host that may be saturated: the free bytes of the volume of `path` (one statfs), then the registered writers by size until `deadlineMilliseconds` (each measurement bounded by its entry budget and cancellable), then, when `census` names a root, the inode holders within `censusEntryLimit` entries. It requests no capacity grant, takes no lease, starts no collector and removes nothing; a writer the deadline reached is listed under `skipped`. The caller's signal cancels it.
 * @see ../🟦️.ts */
export async function diskDiagnosticV1(input:Readonly<{path:string;facts?:()=>(DiskFactsV1|undefined);writers:readonly DiskWriterV1[];deadlineMilliseconds?:number;writerMilliseconds?:number;count?:number;census?:Readonly<{root:string}>;signal?:AbortSignal}>):Promise<DiskDiagnosticV1>{
 const deadlineMilliseconds=Math.min(input.deadlineMilliseconds??P.deadlineMilliseconds,P.maximumDeadlineMilliseconds),deadline=AbortSignal.timeout(deadlineMilliseconds);
 const facts=input.facts??(()=>{const space=freeSpaceSyncV1(input.path,{nearest:true});return space?.totalBytes===undefined||!(space.totalBytes>0)?undefined:{partition:volumeMountOfV1(input.path),totalBytes:space.totalBytes,freeBytes:Math.min(space.totalBytes,space.availableBytes)};});
 const found=facts(),volume=found===undefined?null:Object.freeze({partition:found.partition,totalBytes:found.totalBytes,freeBytes:found.freeBytes,usedPercent:Math.round((found.totalBytes-found.freeBytes)/found.totalBytes*1000)/10});
 const writerMilliseconds=input.writerMilliseconds??P.writerMilliseconds,completed=new Set<string>();
 const wrapped=input.writers.map(writer=>({...writer,measure:async(scope?:AbortSignal)=>{
  const slice=AbortSignal.any([...scope===undefined?[]:[scope],AbortSignal.timeout(writerMilliseconds)]);
  const cut=new Promise<never>((_,fail)=>slice.addEventListener("abort",()=>fail(slice.reason),{once:true}));
  const bytes=await Promise.race([Promise.resolve(writer.measure(slice)),cut]);completed.add(writer.row.id);return bytes;
 }}));
 const consumers=await consumersOfV1(wrapped,input.signal,input.count??P.consumerCount,{deadline});
 const skipped=input.writers.map(writer=>writer.row.id).filter(id=>!completed.has(id)),census=input.census===undefined||input.signal?.aborted===true?[]:inodeCensusV1(input.census.root,P.censusEntryLimit,input.signal).slice(0,P.censusRows);
 return Object.freeze({version:1,volume,consumers,measured:completed.size,total:input.writers.length,skipped:Object.freeze(skipped),cut:skipped.length>0,deadlineMilliseconds,writerMilliseconds,census:Object.freeze(census)});
}

/** 🗒️ Renders a diagnostic as lines in one language (`both` prints English, then German). Pure. */
export function formatDiskDiagnosticV1(report:DiskDiagnosticV1,language:DiskLanguageV1,path:string):readonly string[]{
 const languages:readonly ("en"|"de")[]=language==="both"?["en","de"]:[language];
 return Object.freeze(languages.flatMap(one=>[
  report.volume===null?say("volume.unknown",one,{path}):say("volume",one,{partition:report.volume.partition,free:formatDiskBytesV1(report.volume.freeBytes),total:formatDiskBytesV1(report.volume.totalBytes),used:report.volume.usedPercent}),
  ...report.consumers.length===0?[say("consumers.none",one)]:report.consumers.map(row=>say("consumer",one,{bytes:formatDiskBytesV1(row.bytes).padStart(10),id:row.id,root:row.root,command:row.command})),
  ...report.census.map(row=>say("census",one,{entries:row.entries,root:row.root,partial:row.partial?say("census.partial",one):""})),
  ...report.cut?[say("cut",one,{seconds:Math.round(report.deadlineMilliseconds/1000),writer:Math.round(report.writerMilliseconds/100)/10,done:report.measured,total:report.total,skipped:report.skipped.join(", ")})]:[],
  say("read-only",one)
 ]));
}

/** 🧷️ Reads `repo cache disk [--json] [--deadline=<seconds>] [--inodes]`; an unknown option or a deadline outside 1 to the maximum seconds is refused in both languages. */
export function diskDiagnosticArgumentsV1(args:readonly string[]):Readonly<{json:boolean;inodes:boolean;deadlineMilliseconds:number}>{
 const both=(key:string,values:Record<string,string|number>={})=>say(key,"en",values)+"\n"+say(key,"de",values);
 let json=false,inodes=false,deadlineMilliseconds:number=P.deadlineMilliseconds;
 for(const argument of args){
  if(argument==="--json")json=true;
  else if(argument==="--inodes")inodes=true;
  else if(argument.startsWith("--deadline=")){const text=argument.slice("--deadline=".length),seconds=Number(text);if(!/^[1-9][0-9]{0,5}$/u.test(text)||seconds*1000>P.maximumDeadlineMilliseconds)throw Error(both("error.deadline",{maximum:P.maximumDeadlineMilliseconds/1000}));deadlineMilliseconds=seconds*1000;}
  else if(!argument.startsWith("--lang="))throw Error(both("error.option",{option:argument}));
 }
 return Object.freeze({json,inodes,deadlineMilliseconds});
}

/** 🩺️ The command `repo cache disk`: binds the real writers of this machine in read-only mode (`dryRun`, no collector is ever called), reads the disk state within the deadline and prints it (JSON with `--json`). Returns 0.
 * @see diskDiagnosticV1 */
export async function runDiskDiagnosticV1(args:readonly string[],context:Readonly<{workspace:string;environment:Readonly<Record<string,string|undefined>>;language:"en"|"de";write(line:string):void;writers?:readonly DiskWriterV1[]}>,ports:Readonly<{signal:AbortSignal}>):Promise<number>{
 const parsed=diskDiagnosticArgumentsV1(args);
 const writers=context.writers??(await import("../🔌️real/🟦️.ts")).realDiskWritersV1({workspace:context.workspace,home:context.environment.HOME??homedir(),tmp:context.environment.TMPDIR??tmpdir(),uid:process.getuid?.()??0,environment:context.environment,dryRun:true,language:context.language});
 const report=await diskDiagnosticV1({path:context.workspace,writers,deadlineMilliseconds:parsed.deadlineMilliseconds,signal:ports.signal,...parsed.inodes?{census:{root:context.workspace}}:{}});
 if(parsed.json)context.write(JSON.stringify(report,null,2));else for(const line of formatDiskDiagnosticV1(report,context.language,context.workspace))context.write(line);
 return 0;
}
