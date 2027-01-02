import type {PackedTableV1} from "../🗜️packed-table/🟦️.ts";
import {snapshotDigestRowsV1} from "../🧮️digest/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Policy.const,names=new Set<string>(policy.basenames);

/** 🕸️ Whether a checkout-relative path is a file whose content decides the project graph: a project manifest or a task configuration.
 * @see ./🧬️schema/🔣️.json */
export const snapshotGraphPathV1=(path:string):boolean=>{const name=path.slice(path.lastIndexOf("/")+1);return names.has(name)||policy.suffixes.some(suffix=>name.endsWith(suffix));};

/** 🧬️ The graph identity of a cut: the snapshot digest framing over the graph files alone, so it moves only when a project manifest or a task configuration does. Rows without a content hash are refused. */
export function snapshotGraphDigestV1(rows:Iterable<readonly [path:string,hash:string|null]>):string{
 const hashes=new Map<string,string>();
 for(const [path,hash] of rows){
  if(!snapshotGraphPathV1(path))continue;
  if(hash===null)throw Error("Source content digest required / Quellprüfsumme erforderlich");
  hashes.set(path,hash);
 }
 return snapshotDigestRowsV1([...hashes.keys()],path=>hashes.get(path)!).digest;
}

/** 🤫️ Whether a set of moved paths leaves the graph untouched: none of them is a graph file. */
export const snapshotGraphQuietV1=(moved:Iterable<string>):boolean=>{for(const path of moved)if(snapshotGraphPathV1(path))return false;return true;};

/** 📇️ The graph rows of a materialized manifest: path and content hash. */
export function* graphRowsOfEntriesV1(entries:Readonly<Record<string,readonly [string,string|null]>>):Generator<readonly [string,string|null]>{for(const path in entries)yield [path,entries[path]![1]];}

/** 🧺️ The graph rows of an active capture, independent of how its entry store is backed. */
export function* graphRowsOfCaptureV1(rows:Iterable<readonly [path:string,fingerprint:string,hash:string|null]>):Generator<readonly [string,string|null]>{
 for(const [path,,hash] of rows)if(snapshotGraphPathV1(path))yield [path,hash];
}

/** 🗜️ The graph rows of a packed manifest: path and content hash. */
export function* graphRowsOfPackedV1(table:Pick<PackedTableV1,"size"|"keyAt"|"valueAt">):Generator<readonly [string,string|null]>{
 for(let index=0;index<table.size;index++){
  const path=table.keyAt(index);
  if(snapshotGraphPathV1(path))yield [path,table.valueAt(index,1)];
 }
}
