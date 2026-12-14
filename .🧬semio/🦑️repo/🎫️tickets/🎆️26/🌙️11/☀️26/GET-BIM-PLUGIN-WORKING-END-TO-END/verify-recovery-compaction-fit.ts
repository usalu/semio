import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {plugin} from "bun";

const stage = resolve(import.meta.dir,"🗑️generated/recovery-compaction-fit");
const rows = readFileSync(stage+"/updates.json");
const hash = data => createHash("sha256").update(data).digest("hex");
assert.equal(hash(rows),"29552118c69d5a49642e548e57951c2494cef4c5625662de31d65676bd5f09cb");
const overlay = new Map();
for (const [path,live,,post] of JSON.parse(rows)) {
  const source = resolve(path);
  const bytes = readFileSync(stage+"/tree/"+path);
  assert.equal(hash(readFileSync(source)),live);
  assert.equal(hash(bytes),post);
  overlay.set(source,bytes);
}
const baseline = process.env.SEMIO_COMPACTION_BASELINE === "1";
if (!baseline) plugin({name:"compaction-fit-exact",setup(build){
  build.onLoad({filter:/disk-watermark.*\.ts$/u},args=>({contents:(overlay.get(args.path)??readFileSync(args.path)).toString(),loader:"ts"}));
}});
const {createDiskWatermarkV1} = await import("/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🎛️controller/🟦️.ts");
const {DISK_WATERMARK_POLICY_V1} = await import("/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts");
const rowsToRun = JSON.parse(readFileSync(resolve(import.meta.dir,"recovery-compaction-fixtures.json"),"utf8"));
const results = [];
let policy = {...DISK_WATERMARK_POLICY_V1, reclaimMode:"enforce"};
for (const row of rowsToRun) {
  let now = 123456;
  let settle;
  const starts = [];
  const controller = createDiskWatermarkV1({
    policy,platform:"darwin",pid:1,
    facts:()=>({partition:"/",totalBytes:row.total,freeBytes:row.host}),
    images:()=>[{id:"dependencies",capacityBytes:row.capacity,freeBytes:row.capacity-row.used,allocatedBytes:row.allocated}],
    now:()=>now,lease:()=>()=>undefined,override:()=>({source:"default"}),write:()=>undefined,publish:()=>undefined,
    run:req=>new Promise(resolve=>{
      starts.push(req.scope);
      settle=()=>resolve({exitCode:0});
      req.signal.addEventListener("abort",()=>resolve({exitCode:null}),{once:true});
    }),
  });
  controller.tick("enforce");
  now+=552;
  controller.tick("enforce");
  assert.deepEqual(starts,[row.want],row.name);
  assert.equal(controller.state().counters.escalated,0,row.name);
  settle?.();
  await new Promise(resolve=>setImmediate(resolve));
  await controller.stop();
  results.push(row.want);
}
console.log(JSON.stringify(results));
