/** 🕳️ Contract of a state root with missing subdirectories: a cache or state directory that does not exist holds nothing to report and nothing to collect, so status and collection succeed with zero bytes for it instead of failing on it; the independent check is the file system itself (`readdirSync` finds nothing there).
 * @see ../../🏃️runner/🟦️.ts */
import {afterAll,beforeAll,expect,test} from "bun:test";
import {existsSync,mkdtempSync,readdirSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {cacheLedgerV1} from "../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {cacheRunnerPortsV1,collectCacheV1,measureCacheTreeV1,reportCacheLedgerV1} from "../../🏃️runner/🟦️.ts";

const ledger=cacheLedgerV1(),trees=new Set(ledger.areas.filter(area=>area.kind==="tree"&&area.root==="native").map(area=>area.id));
let workspace="";
const ports=()=>cacheRunnerPortsV1({signal:new AbortController().signal,now:()=>Date.now(),progress:async()=>{},exclusive:async()=>({release:()=>{}}),alive:()=>false});
const output={write:(_line:string)=>{},language:"en" as const};
beforeAll(()=>{workspace=mkdtempSync(join(tmpdir(),"cgc-missing-"));});
afterAll(()=>{rmSync(workspace,{recursive:true,force:true});});

test("a missing directory measures as absent with zero bytes",async()=>{
 const missing=join(workspace,ledger.roots.native.directory,"b","l");
 expect(existsSync(missing)).toBe(false);
 expect(await measureCacheTreeV1(missing,ports(),1000)).toMatchObject({present:false,bytes:0,entries:0,partial:false});
});

test("status of a root without any subdirectory reports every tree area as empty",async()=>{
 const report=await reportCacheLedgerV1(workspace,ledger,ports(),undefined,trees,{deep:true});
 expect(readdirSync(workspace)).toEqual([]);
 expect(report.areas.length).toBeGreaterThan(0);
 for(const row of report.areas)expect(row.usedBytes??0,row.id).toBe(0);
});

test("a dry run and a real collection of a root without any subdirectory succeed and remove nothing",async()=>{
 for(const dryRun of [true,false]){
  const result=await collectCacheV1(workspace,ledger,{dryRun,only:trees},ports(),output,undefined as never);
  expect(result.failed,String(dryRun)).toEqual([]);expect(result.removed).toEqual([]);expect(result.freedBytes).toBe(0);
 }
 expect(readdirSync(workspace)).not.toContain(ledger.roots.native.directory);
});
