/** 🧾️ One checksum for the whole staged text of a gate: the paths in order of their code units, each with its operation and the checksum of what it leaves. The machine that ran the gate answers with it, and the caller takes no answer that names another text.
 * @see ./🧪️tests/🔣️.json */
import {createHash} from "node:crypto";

/** 🧾️ The part of a changeset entry that says what lies on disk. */
export type StagedTextRowV1=Readonly<{path:string;op:"write"|"delete";after?:string|null}>;

const sha256=(bytes:Uint8Array|string):string=>createHash("sha256").update(bytes).digest("hex");

/** 🧾️ The checksum of a staged text: SHA-256 of the UTF-8 JSON array of `[path, op, checksum or null]`, sorted by the UTF-16 code units of the path. */
export const stagedTextDigestV1=(entries:readonly StagedTextRowV1[]):string=>sha256(JSON.stringify(entries.map(row=>[row.path,row.op,row.op==="write"?row.after??null:null] as const).sort((left,right)=>left[0]<right[0]?-1:left[0]>right[0]?1:0)));

/** 🔏️ Hands on bytes only when they are the ones their checksum names. */
export async function provenBytesV1(after:string,read:(after:string)=>Promise<Uint8Array>):Promise<Uint8Array>{
 const bytes=await read(after),found=sha256(bytes);
 if(found!==after)throw Error(`staged text ${after.slice(0,12)} arrived as ${found.slice(0,12)}`);
 return bytes;
}

/** 💽️ The checksum of what lies on disk at the staged paths (`read` answers the bytes, `undefined` without a file): equal to `stagedTextDigestV1` exactly when every write is there and every delete is gone. */
export const stagedDiskDigestV1=(entries:readonly StagedTextRowV1[],read:(path:string)=>Uint8Array|undefined):string=>stagedTextDigestV1(entries.map(row=>{const bytes=read(row.path);return bytes===undefined?{path:row.path,op:"delete" as const}:{path:row.path,op:"write" as const,after:sha256(bytes)};}));

/** 🔎️ The first entry whose file is not what the staged text says (`read` answers the bytes on disk, `undefined` without a file); nothing when all are. */
export function stagedTextDriftV1(entries:readonly StagedTextRowV1[],read:(path:string)=>Uint8Array|undefined):string|undefined{
 return entries.find(row=>{const bytes=read(row.path);return row.op==="delete"?bytes!==undefined:bytes===undefined||sha256(bytes)!==row.after;})?.path;
}
