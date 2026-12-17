import assert from 'node:assert/strict';import {readFile} from 'node:fs/promises';
const base='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/',runner=base+'🏃️runner/🟦️.ts',test=base+'🧪️tests/🟦️.ts',fixturePath=base+'🧪️tests/🧫️snapshot-namespace-gc.json',a=await readFile(runner,'utf8'),b=await readFile(test,'utf8'),fixture=await readFile(import.meta.dir+'/snapshot-namespace-gc.json','utf8');assert(!await Bun.file(fixturePath).exists());
const once=(s,o,n)=>{assert(o);assert.equal(s.split(o).length,2,o);return s.replace(o,()=>n)};
let source=once(a,'holder=guard===undefined?undefined:await cacheSnapshotHolderV1(unit,ports,guard==="snapshot")','holder=guard==="snapshot"?"snapshot:owner-managed":guard===undefined?undefined:await cacheSnapshotHolderV1(unit,ports,false)');source=once(source,'held=(row.guard===undefined?undefined:await cacheSnapshotHolderV1(path,ports,row.guard==="snapshot"))','held=(row.guard==="snapshot"?"snapshot:owner-managed":row.guard===undefined?undefined:await cacheSnapshotHolderV1(path,ports,false))');
const law=String.raw`

test("generic GC never recursively removes a snapshot namespace even across startup",async()=>{
 reset();
 const cases=snapshotNamespaceCases;
 for(const row of cases.cases){
  const base="r/cache/snapshots/"+row.id+"/c/",generation="0123456789ab";
  file(base+generation+"/"+cases.marker,20,2*DAY);
  if(row.holder){const holder=String(process.pid)+(row.kind==="scoped"?"-0123456789abcdef0123456789abcdef":"");file(base+".holders/"+generation+"/"+holder,1,2*DAY);}
 }
 file("r/cache/t1/ordinary/data",20,2*DAY);
 const owner={id:"source-snapshots",root:"repository",kind:"tree",directory:"snapshots",budget:{bytes:1},collect:{unusedAgeMs:1,quietMs:0,custody:"quiet",guard:"snapshot"},writers:["w"],purpose};
 const guarded={...ledger,areas:[...ledger.areas,owner]} as CacheLedgerV1;
 const result=await collectCacheV1(workspace,guarded,{dryRun:false,only:new Set(["source-snapshots","t1"]),reclaimBytes:1<<25},ports(),lines(),partitions);
 expect(result.removed.some(row=>row.target==="source-snapshots")).toBe(false);
 for(const row of cases.cases){const base=join(workspace,"r/cache/snapshots",row.id,"c");expect(existsSync(join(base,"0123456789ab",cases.marker))).toBe(true);if(row.holder){const holder=String(process.pid)+(row.kind==="scoped"?"-0123456789abcdef0123456789abcdef":"");expect(existsSync(join(base,".holders","0123456789ab",holder))).toBe(true);}}
 expect(existsSync(join(workspace,"r/cache/t1/ordinary/data"))).toBe(false);
});
`;
export const plannedEdits=[[runner,a,source],[test,b,'import snapshotNamespaceCases from "./🧫️snapshot-namespace-gc.json" with {type:"json"};\n'+once(once(once(b,'mkdtempSync(join(tmpdir(),"cgc-"))','mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(),"cgc-"))'),' expect(calls).toBe(1);\n expect(result.removed).toEqual([]);\n expect(out.out.some(line=>line.includes("pid:"+process.pid))).toBe(true);',' expect(calls).toBe(0);\n expect(result.removed).toEqual([]);\n expect(out.out.some(line=>line.includes("snapshot:owner-managed"))).toBe(true);'),'test("collection rechecks snapshot custody before removal"','test("collection delegates the snapshot namespace to its owner"')+law],[fixturePath,null,fixture]];assert(!Bun.argv.includes('--apply'));console.log('Snapshot namespace generic-GC fail-close staged.');
