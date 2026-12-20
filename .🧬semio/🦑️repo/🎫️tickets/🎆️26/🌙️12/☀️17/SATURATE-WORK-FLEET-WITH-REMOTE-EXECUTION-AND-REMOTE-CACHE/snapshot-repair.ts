/** 📸️ Folds the store with the repaired snapshot rule (running head of a held batch, replay of the retained journal below the snapshot cursors), lists the paths whose head the newest snapshot kept older than the journal and, with `--write <origin>`, writes the mended snapshot as `snapshots/<origin>/<hlc>.json`.
 * Usage: bun snapshot-repair.ts <store> <out-paths.txt> [--write <origin>] */
import {writeFileSync} from "node:fs";
import {readNewestSnapshotV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts";
import {foldStoreV1,storeHeldFoldV1,snapshotV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧮️operations/🟦️.ts";
const [store,out]=process.argv.slice(2),write=process.argv.indexOf("--write")>=0?process.argv[process.argv.indexOf("--write")+1]:undefined;
const base=await readNewestSnapshotV1(store!);
if(base===undefined)throw Error("no snapshot");
console.error("base",base.hlc,base.manifest.size);
const folded=await foldStoreV1(store!,storeHeldFoldV1(store!),undefined,()=>{},Date.now,true);
console.error("folded",folded.hlc,folded.manifest.size);
const changed:string[]=[],rows:string[]=[];
for(const [path,entry] of folded.manifest.entries()){
 const before=base.manifest.get(path);
 if(before!==undefined&&before.hlc<entry.hlc&&entry.operation==="put"&&entry.hlc<=base.hlc){changed.push(path);rows.push(JSON.stringify({path,hlc:entry.hlc,sha256:entry.sha256,was:before.hlc,wasSha256:before.operation==="put"?before.sha256:null}));}
}
console.error("heads older than the journal retains (inside the snapshot cursors):",changed.length);
writeFileSync(out!,changed.join("\n")+"\n");writeFileSync(`${out}.jsonl`,rows.join("\n")+"\n");
if(write!==undefined){const made=await snapshotV1(store!,write);console.error("snapshot",JSON.stringify(made));}
