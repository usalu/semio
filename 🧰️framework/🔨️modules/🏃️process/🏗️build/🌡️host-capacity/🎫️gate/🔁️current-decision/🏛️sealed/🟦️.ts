import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,readdirSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {dirname,join,posix} from "node:path";

/** 🏛️ The sealed snapshot a process runs from, as its command line names it: the store directory of its entry (`<store>/<entry key>/<loader>.loader.js`) and the digest of the snapshot it was started on. `undefined` for a process that does not run from a sealed loader (a live tree, a test). */
export type SealedRunV1=Readonly<{directory:string;digest:string}>;

const HEX64=/^[0-9a-f]{64}$/u,IMPORT=/(?:from|import)\s*\(?\s*["'](\.{1,2}\/[^"']+)["']/gu;

/** 🏛️ Reads the sealed run of a command line (`argv[1]` the loader of the store, `argv[2]` the digest of the snapshot it loads). */
export function sealedRunOfV1(argv:readonly string[]):SealedRunV1|undefined{
 const loader=argv[1],digest=argv[2];
 return loader!==undefined&&digest!==undefined&&loader.endsWith(".loader.js")&&HEX64.test(digest)?Object.freeze({directory:dirname(loader),digest}):undefined;
}

/** 🏛️ The digest of the snapshot the pointer of the store names now (the one a promotion moved it to), `undefined` when the pointer is unreadable. A change of the live tree alone never moves it: only a promotion does. */
export function sealedCurrentDigestV1(directory:string):string|undefined{
 try{const value=JSON.parse(readFileSync(join(directory,"current.json"),"utf8")) as {digest?:unknown};return typeof value.digest==="string"&&HEX64.test(value.digest)?value.digest:undefined;}catch{return undefined;}
}

const locator=(buffer:Buffer)=>(path:string):Readonly<{sha256:string;bytes:Buffer}>|undefined=>{
 const needle=Buffer.from(`{"path":${JSON.stringify(path)},"sha256":"`),at=buffer.indexOf(needle);if(at<0)return undefined;
 const shaAt=at+needle.length,marker='","base64":"',start=shaAt+64+marker.length;
 if(buffer.toString("latin1",shaAt+64,start)!==marker)return undefined;
 const end=buffer.indexOf(0x22,start);if(end<0)return undefined;
 return Object.freeze({sha256:buffer.toString("latin1",shaAt,shaAt+64),bytes:Buffer.from(buffer.toString("latin1",start,end),"base64")});
};

/** 🧑‍🏭️ The program of a fresh evaluator: one JSON line in, one JSON line out (`{evaluation}` or `{error}`), the decision code loaded once from the path in its first argument; it ends when its input ends or after `idleMilliseconds` without a request, so it never outlives the wait that asked for it. */
export const FRESH_EVALUATOR_SOURCE_V1=`import {pathToFileURL} from "node:url";import {createInterface} from "node:readline";
const decision=await import(pathToFileURL(process.argv[2]).href),idle=Number(process.argv[3]??30000);let timer=setTimeout(()=>process.exit(0),idle);
for await(const line of createInterface({input:process.stdin})){clearTimeout(timer);
 try{const i=JSON.parse(line);process.stdout.write(JSON.stringify({evaluation:decision.evaluateHostCapacityV1(i.policy,i.host,i.ledger,i.waiters,i.nowMs)})+"\\n");}catch(error){process.stdout.write(JSON.stringify({error:String(error)})+"\\n");}
 timer=setTimeout(()=>process.exit(0),idle);}
`;

/** 🏛️ Takes the decision code of a sealed snapshot out of the store: the entry file and every file it imports by a relative path (transitively) are read from the snapshot `<digest>.json` (each checked against the digest it carries) into `<store>/decision-<digest prefix>` with the program of the evaluator beside them, once per snapshot (the first process that needs it writes it, the others find it); answers the path of the entry there, `undefined` when the snapshot lacks the code or is unreadable. The snapshot is read as bytes and searched, never parsed.
 * @see sealedCurrentDigestV1 */
export function materializeSealedDecisionV1(directory:string,digest:string,entryRelative:string):Readonly<{entry:string;program:string}>|undefined{
 const target=join(directory,"decision-"+digest.slice(0,16)),entry=join(target,...entryRelative.split("/")),program=join(target,"evaluator.mjs");
 if(existsSync(entry)&&existsSync(program))return Object.freeze({entry,program});
 let buffer:Buffer;try{buffer=readFileSync(join(directory,digest+".json"));}catch{return undefined;}
 const find=locator(buffer),files=new Map<string,Buffer>(),visited=new Set<string>(),stack=[entryRelative];
 while(stack.length>0&&files.size<4096){
  const relative=stack.pop()!;if(visited.has(relative))continue;visited.add(relative);
  for(const candidate of /\.[a-z]+$/u.test(relative)?[relative]:[relative+".ts",relative+"/🟦️.ts"]){
   const row=find(candidate);if(row===undefined)continue;
   if(createHash("sha256").update(row.bytes).digest("hex")!==row.sha256)return undefined;
   files.set(candidate,row.bytes);
   if(!candidate.endsWith(".json"))for(const match of row.bytes.toString("utf8").matchAll(IMPORT))stack.push(posix.normalize(posix.join(posix.dirname(candidate),match[1]!)));
   break;
  }
 }
 if(!files.has(entryRelative))return undefined;
 const staging=target+".staging-"+process.pid;
 try{
  rmSync(staging,{recursive:true,force:true});
  for(const [relative,bytes] of files){const path=join(staging,...relative.split("/"));mkdirSync(dirname(path),{recursive:true});writeFileSync(path,bytes);}
  writeFileSync(join(staging,"evaluator.mjs"),FRESH_EVALUATOR_SOURCE_V1);
  try{renameSync(staging,target);}catch{rmSync(staging,{recursive:true,force:true});}
 }catch{rmSync(staging,{recursive:true,force:true});return undefined;}
 retireStaleDecisions(directory,target);
 return existsSync(entry)?Object.freeze({entry,program}):undefined;
}

const retireStaleDecisions=(directory:string,keep:string):void=>{
 try{for(const name of readdirSync(directory)){const path=join(directory,name);if(name.startsWith("decision-")&&path!==keep&&Date.now()-statSync(path).mtimeMs>600_000)rmSync(path,{recursive:true,force:true});}}catch{}
};
