import {createHash,type Hash} from "node:crypto";
import {createReadStream,createWriteStream} from "node:fs";
import {chmod,lstat,open,readdir,rename,rm,utimes} from "node:fs/promises";
import {join} from "node:path";
import {Transform} from "node:stream";
import {pipeline} from "node:stream/promises";
import {createGunzip,createGzip} from "node:zlib";
import {readRunRecordV1,RUN_RECORD_POLICY_V1,type RunRecordV1} from "../🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🗜️ The declared numbers and names of packed run outputs.
 * @see ./🧬️schema/🔣️.json */
export const RUN_PACK_POLICY_V1=schema.definitions.Policy.const;
export type RunPackPolicyV1=typeof RUN_PACK_POLICY_V1;
export type RunPackReceiptV1=Readonly<{runs:number;beforeBytes:number;afterBytes:number}>;

const idPattern=new RegExp(RUN_RECORD_POLICY_V1.idPattern,"u");

/** ⚖️ Whether the output of a run is packed now, pure: its record says that it ended long enough ago and by itself (a run that still says running may only look dead), nobody wrote to the output since, and the output is worth a block. */
export function runPackDueV1(input:Readonly<{record:Pick<RunRecordV1,"state"|"finishedAtMs">|null;output:Readonly<{bytes:number;writtenMs:number}>;now:number}>,policy:RunPackPolicyV1=RUN_PACK_POLICY_V1):boolean{
 const{record,output,now}=input;
 return record!==null&&record.state!=="running"&&typeof record.finishedAtMs==="number"&&now-Math.max(record.finishedAtMs,output.writtenMs)>=policy.minimumEndedMilliseconds&&output.bytes>=policy.minimumBytes;
}

const digesting=(hash:Hash):Transform=>new Transform({transform(chunk,_encoding,done){hash.update(chunk as Buffer);done(null,chunk);}});
const digestOfPacked=async(file:string,hash:Hash,signal:AbortSignal|undefined):Promise<void>=>{await pipeline(createReadStream(file),createGunzip(),async source=>{for await(const chunk of source)hash.update(chunk as Buffer);},{signal});};

/** 📦️ Packs the output of one run folder and answers the bytes before and after, `undefined` when the folder is left as it is. The packed file is read back and compared before the output goes; an output written to meanwhile stays. The times of the output and of the folder are kept, so the bounds of the records judge a packed run by the same age. An output that a late writer began anew beside a packed one is added to it (a gzip file may hold several members); an output the packed file already holds, left by a pass that ended between the two steps, only goes.
 * @see https://www.rfc-editor.org/rfc/rfc1952#section-2.2 */
export async function packRunOutputV1(directory:string,now:number,signal?:AbortSignal,policy:RunPackPolicyV1=RUN_PACK_POLICY_V1):Promise<Readonly<{beforeBytes:number;afterBytes:number}>|undefined>{
 const output=join(directory,RUN_RECORD_POLICY_V1.outputFile),packed=join(directory,policy.packedFile),pending=packed+"."+process.pid+".tmp";
 const before=await lstat(output).catch(()=>undefined);
 if(before===undefined||!before.isFile()||!runPackDueV1({record:readRunRecordV1(directory),output:{bytes:before.size,writtenMs:before.mtimeMs},now},policy))return undefined;
 const folder=await lstat(directory),earlier=await lstat(packed).catch(()=>undefined),written=createHash("sha256"),readBack=createHash("sha256");
 try{
  if(earlier!==undefined){
   const alone=createHash("sha256"),known=createHash("sha256");await pipeline(createReadStream(output),async source=>{for await(const chunk of source)alone.update(chunk as Buffer);},{signal});
   if(await digestOfPacked(packed,known,signal).then(()=>known.digest("hex")===alone.digest("hex"))){await rm(output,{force:true});return Object.freeze({beforeBytes:before.size+earlier.size,afterBytes:earlier.size});}
   await pipeline(createReadStream(packed),createWriteStream(pending,{flags:"wx",mode:before.mode&0o777}),{signal});await digestOfPacked(packed,written,signal);
  }
  await pipeline(createReadStream(output),digesting(written),createGzip({level:policy.level}),createWriteStream(pending,{flags:earlier===undefined?"wx":"a",mode:before.mode&0o777}),{signal});
  await digestOfPacked(pending,readBack,signal);
  const handle=await open(pending,"r+");try{await handle.sync();}finally{await handle.close();}
  const after=await lstat(output),size=(await lstat(pending)).size;
  if(written.digest("hex")!==readBack.digest("hex")||after.size!==before.size||after.mtimeMs!==before.mtimeMs||after.ino!==before.ino)return undefined;
  await chmod(pending,before.mode&0o777);await utimes(pending,before.atime,before.mtime);
  await rename(pending,packed);await rm(output,{force:true});
  return Object.freeze({beforeBytes:before.size+(earlier?.size??0),afterBytes:size});
 }finally{await rm(pending,{force:true});await utimes(directory,folder.atime,folder.mtime).catch(()=>undefined);}
}

/** 🗜️ Packs the outputs of the ended runs of one runs folder, the oldest first, until all are packed, the time of a pass is over or the caller cancels; a run that cannot be packed never stops the next. A dry run counts what is due and changes nothing. */
export async function packEndedRunsV1(input:Readonly<{directory:string;dryRun?:boolean;now?:()=>number;signal?:AbortSignal;policy?:RunPackPolicyV1;progress?:(runs:number)=>Promise<void>|void}>):Promise<RunPackReceiptV1>{
 const now=input.now??Date.now,policy=input.policy??RUN_PACK_POLICY_V1,began=performance.now();
 let runs=0,beforeBytes=0,afterBytes=0;
 for(const name of(await readdir(input.directory).catch(()=>[] as string[])).filter(entry=>idPattern.test(entry)).sort()){
  if(performance.now()-began>=policy.maximumMilliseconds)break;
  input.signal?.throwIfAborted();
  const folder=join(input.directory,name);
  if(input.dryRun===true){
   const output=await lstat(join(folder,RUN_RECORD_POLICY_V1.outputFile)).catch(()=>undefined);
   if(output?.isFile()===true&&runPackDueV1({record:readRunRecordV1(folder),output:{bytes:output.size,writtenMs:output.mtimeMs},now:now()},policy)){runs++;beforeBytes+=output.size;}
   continue;
  }
  const done=await packRunOutputV1(folder,now(),input.signal,policy).catch(error=>{input.signal?.throwIfAborted();void error;return undefined;});
  if(done===undefined)continue;
  runs++;beforeBytes+=done.beforeBytes;afterBytes+=done.afterBytes;await input.progress?.(runs);
 }
 return Object.freeze({runs,beforeBytes,afterBytes});
}

/** 🗣️ The line a pass prints in one language, `undefined` when it packed nothing. */
export function runPackLineV1(receipt:RunPackReceiptV1,language:"en"|"de"):string|undefined{
 if(receipt.runs===0)return undefined;
 const mebibytes=(bytes:number):string=>(bytes/1024**2).toFixed(1),values:Readonly<Record<string,string|number>>={runs:receipt.runs,before:mebibytes(receipt.beforeBytes),after:mebibytes(receipt.afterBytes)};
 return schema.definitions.Messages.const[language].packed.replace(/\{([a-z]+)\}/gu,(token,key:string)=>String(values[key]??token));
}
