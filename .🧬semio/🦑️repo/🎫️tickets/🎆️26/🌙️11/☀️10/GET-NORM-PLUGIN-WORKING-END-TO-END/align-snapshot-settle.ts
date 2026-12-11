import {createHash} from "node:crypto";
import {lstat,readFile,realpath,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";

export type AlignmentFileV1=Readonly<{path:string;sha256:string}>;
const validPath=(path:string)=>path!==""&&!path.includes("\\")&&!path.includes(":")&&!path.split("/").some(part=>part===""||part==="."||part==="..")&&!/[\u0000-\u001f]/u.test(path);
const digest=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");

/** 🔒️ Reads a bounded non-executable regular file without following a path through a symbolic link. */
export async function alignmentReadV1(root:string,path:string,signal:AbortSignal):Promise<Buffer>{
 signal.throwIfAborted();if(!validPath(path))throw Error(`Unsafe alignment path: ${path}`);
 const physical=await realpath(root),file=join(physical,...path.split("/")),info=await lstat(file);
 if(!info.isFile()||info.isSymbolicLink()||(info.mode&0o111)!==0||info.size>16777216||await realpath(file)!==resolve(file))throw Error(`Alignment requires a bounded non-executable regular file: ${path}`);
 const bytes=await readFile(file,{signal});if(bytes.length!==info.size)throw Error(`Alignment file changed while reading: ${path}`);return bytes;
}

/** 🧾️ Requires each pinned hash to be unique and bound to the held snapshot's row ledger. */
export function alignmentPinsV1(pins:readonly AlignmentFileV1[],ledger:ReadonlyMap<string,string>,authored:readonly AlignmentFileV1[]):void{
 if(!pins.length||!authored.length)throw Error("Pinned dependencies and authored file hashes are required");
 const seen=new Set<string>();
 for(const row of [...pins,...authored]){if(!validPath(row.path)||!/^[a-f0-9]{64}$/u.test(row.sha256)||seen.has(row.path))throw Error(`Invalid or duplicate alignment file: ${row.path}`);seen.add(row.path);}
 for(const row of pins)if(ledger.get(row.path)!==row.sha256)throw Error(`Parent ledger does not bind ${row.path}`);
}

/** 🌳️ Binds new receipts to the parent and older receipt path rosters to parent rows. */
export function alignmentClosureV1(ledger:ReadonlyMap<string,string>,rosters:ReadonlyMap<string,ReadonlyMap<string,string|null>>,authored:readonly AlignmentFileV1[]):ReadonlyMap<string,string|null>{
 const union=new Set<string>();
 for(const [id,rows] of rosters)for(const [path,hash] of rows){union.add(path);if((id==="norm"||id==="norm-eurocode")&&(ledger.get(path)??null)!==hash)throw Error(`Parent receipt row mismatch: ${id} ${path}`);}
 const base=rosters.get("norm");if(!base||!rosters.has("norm-eurocode"))throw Error("Base and Eurocode attestations are required");
 if(!authored.some(row=>base.has(row.path)))throw Error("At least one authored file must be a Base source");
 for(const row of authored)for(const [id,rows] of rosters)if(id!=="norm"&&rows.has(row.path))throw Error(`Authored file overlaps retained component ${id}: ${row.path}`);
 const changed=new Map(authored.map(row=>[row.path,row.sha256]));
 return new Map([...union].map(path=>[path,changed.get(path)??ledger.get(path)??null]));
}

/** 🧬️ Rewrites only the named private staged files and returns them for the official snapshot rehash. */
export function alignmentSettlerV1(input:Readonly<{parent:string;workspace:string;pins:readonly AlignmentFileV1[];authored:readonly AlignmentFileV1[];progress?:(text:string)=>void}>){
 return async ({stage,files,signal}:{stage:string;files:readonly string[];signal:AbortSignal}):Promise<readonly string[]>=>{
  const present=new Set(files),check=async(root:string,row:AlignmentFileV1)=>{const bytes=await alignmentReadV1(root,row.path,signal);if(digest(bytes)!==row.sha256)throw Error(`Alignment hash changed: ${row.path}`);return bytes;};
  for(const row of input.authored){if(!present.has(row.path))throw Error(`Authored file absent from stage: ${row.path}`);await check(input.workspace,row);await check(stage,row);}
  for(const row of input.pins){
   signal.throwIfAborted();if(!present.has(row.path))throw Error(`Pinned file absent from stage: ${row.path}`);
   const bytes=await check(input.parent,row);await alignmentReadV1(stage,row.path,signal);
   if((await lstat(join(stage,...row.path.split("/")))).nlink!==1)throw Error(`Staged alignment file is not privately owned: ${row.path}`);
   await writeFile(join(stage,...row.path.split("/")),bytes,{signal});await check(stage,row);
   input.progress?.(`retained ${row.path} ${row.sha256}`);
  }
  for(const row of input.authored)await check(input.workspace,row);
  return input.pins.map(row=>row.path);
 };
}
