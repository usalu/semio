import {mkdtempSync,rmSync} from "node:fs";
import {join} from "node:path";
import type {Database} from "bun:sqlite";
import {snapshotRecordDigestEntriesV1} from "../🧮️digest/🟦️.ts";
import {snapshotManifestRowsV1,type SnapshotManifestRowV1} from "../📜️manifest/💾️closed-publication/🟦️.ts";
import type {SnapshotHashEntriesV1} from "../🧮️digest/📁️files/🟦️.ts";
import type {SnapshotVerificationPortV1} from "../🩺️verification/🟦️.ts";

type Entry = readonly [fingerprint:string,digest:string|null];
type DigestRow = readonly [path:string,fingerprint:string,digest:string|null];

/** 🧾️ The owned projection required while an open lane converges, verifies and publishes its rows. */
export type SnapshotCaptureEntriesV1 = SnapshotHashEntriesV1 & SnapshotVerificationPortV1 & Readonly<{
 size:number;
 set:(path:string,entry:Entry,written?:string)=>void;
 transaction:(mutate:()=>void)=>void;
 rows:()=>Iterable<DigestRow>;
 publicationRows:()=>Iterable<SnapshotManifestRowV1>;
 digestRows:()=>Iterable<DigestRow>;
 unknownHashPaths:()=>Iterable<string>;
}>;

/** 🗂️ Continues a materialized sealed inventory without copying its records. */
export function snapshotRecordCaptureEntriesV1(entries:Record<string,[string,string|null]>):SnapshotCaptureEntriesV1{
 const times=new Map<string,string>();
 let size=Object.keys(entries).length;
 const has=(path:string)=>Object.hasOwn(entries,path);
 const publicationRows=()=>snapshotManifestRowsV1(entries);
 return {
  get size(){return size;},
  has,
  get:path=>has(path)?entries[path]:undefined,
  writtenMtime:path=>times.get(path),
  set(path,[fingerprint,digest],written){
   if(!has(path))size++;
   Object.defineProperty(entries,path,{value:[fingerprint,digest],writable:true,configurable:true,enumerable:true});
   if(written===undefined)times.delete(path);else times.set(path,written);
  },
  setHash(path,digest){entries[path]![1]=digest;},
  forget(path){if(has(path))size--;delete entries[path];times.delete(path);},
  transaction:mutate=>mutate(),
  *paths(){for(const [path] of publicationRows())yield path;},
  *rows(){for(const [path,[fingerprint,digest]] of publicationRows())yield [path,fingerprint,digest];},
  publicationRows,
  digestRows:()=>snapshotRecordDigestEntriesV1(entries),
  *unknownHashPaths(){for(const [path,[,digest]] of publicationRows())if(digest===null)yield path;},
 };
}

const pageSize=128;
const scratchSchema=`
 CREATE TABLE entries (
  path TEXT PRIMARY KEY NOT NULL,
  fingerprint TEXT NOT NULL,
  digest TEXT,
  written TEXT
 ) WITHOUT ROWID;
 CREATE INDEX unresolved ON entries(path) WHERE digest IS NULL;
`;
type ScratchRow = Readonly<{path:string;fingerprint:string;digest:string|null;written:string|null}>;

function snapshotDiskEntriesV1(database:Database):SnapshotCaptureEntriesV1{
 database.exec("PRAGMA locking_mode=EXCLUSIVE; PRAGMA journal_mode=MEMORY; PRAGMA synchronous=OFF;");
 database.exec(scratchSchema);
 const count=database.query<{size:number},[]>("SELECT count(*) AS size FROM entries");
 const find=database.query<ScratchRow,[string]>("SELECT * FROM entries WHERE path=?");
 const findPath=database.query<{path:string},[string]>("SELECT path FROM entries WHERE path=?");
 const update=database.query("INSERT INTO entries VALUES (?,?,?,?) ON CONFLICT(path) DO UPDATE SET fingerprint=excluded.fingerprint,digest=excluded.digest,written=excluded.written");
 const updateHash=database.query("UPDATE entries SET digest=? WHERE path=?");
 const remove=database.query("DELETE FROM entries WHERE path=?");
 const page=database.query<ScratchRow,[string,number]>("SELECT * FROM entries WHERE path>? ORDER BY path LIMIT ?");
 const paths=database.query<{path:string},[string,number]>("SELECT path FROM entries WHERE path>? ORDER BY path LIMIT ?");
 const unresolved=database.query<{path:string},[string,number]>("SELECT path FROM entries WHERE digest IS NULL AND path>? ORDER BY path LIMIT ?");
 function* pages<Row extends {path:string}>(load:(after:string,limit:number)=>Row[]):Generator<Row>{
  let after="";
  for(;;){
   const rows=load(after,pageSize);
   if(rows.length===0)return;
   after=rows[rows.length-1]!.path;
   yield* rows;
  }
 }
 function* rows():Generator<DigestRow>{
  for(const {path,fingerprint,digest} of pages((after,limit)=>page.all(after,limit)))yield [path,fingerprint,digest];
 }
 return {
  get size(){return count.get()!.size;},
  has:path=>findPath.get(path)!==null,
  get(path){const row=find.get(path);return row===null?undefined:[row.fingerprint,row.digest];},
  writtenMtime:path=>find.get(path)?.written??undefined,
  set:(path,[fingerprint,digest],written)=>{update.run(path,fingerprint,digest,written??null);},
  setHash:(path,digest)=>{updateHash.run(digest,path);},
  forget:path=>{remove.run(path);},
  transaction:mutate=>database.transaction(mutate)(),
  *paths(){for(const row of pages((after,limit)=>paths.all(after,limit)))yield row.path;},
  rows,
  *publicationRows(){for(const [path,fingerprint,digest] of rows())yield [path,[fingerprint,digest]];},
  digestRows:rows,
  *unknownHashPaths(){for(const row of pages((after,limit)=>unresolved.all(after,limit)))yield row.path;},
 };
}

/** 💾️ Projects a fresh or replaying capture into a bounded scratch index inside its held lane lease. */
export async function withSnapshotScratchEntriesV1<Result>(lease:string,run:(fresh:()=>Promise<SnapshotCaptureEntriesV1>)=>Promise<Result>):Promise<Result>{
 const directories:string[]=[],handles:Database[]=[];
 try{
  return await run(async()=>{
   const {Database}=await import("bun:sqlite");
   const directory=mkdtempSync(join(lease,"entries-"));
   directories.push(directory);
   const handle=new Database(join(directory,"capture.db"),{strict:true});
   handles.push(handle);
   return snapshotDiskEntriesV1(handle);
  });
 }finally{
  try{for(const handle of handles)handle.close();}
  finally{for(const directory of directories)rmSync(directory,{recursive:true,force:true});}
 }
}
