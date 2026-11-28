/** 🔎️ Contract: `repo cache verify --remote [--repair]` reads the action results of the cache directory on disk against the host blob store, tells intact, partial and dangling entries apart in both languages, exits 1 on damage without `--repair` and 0 with it, and a repair removes nothing but the damaged entries. */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,rmSync,unlinkSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {CAS_POLICY_V1} from "../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🧬️schema/🟦️.ts";
import {createCasStoreV1} from "../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🗃️store/🟦️.ts";
import {cacheRunnerPortsV1} from "../m118.ts";
import {runCacheLedgerCommandV1} from "../m117.ts";
import {RemoteCacheStoreV1} from "../m81.ts";
import {publishEntryV1} from "../m84.ts";
import {remoteCacheVerifyTextV1,verifyRemoteCacheV1} from "../m75.ts";

const scratch:string[]=[],folder=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`rcache-verify-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const ports=()=>cacheRunnerPortsV1({signal:new AbortController().signal,progress:async()=>{},exclusive:async()=>undefined});

const world=async()=>{
 const casRoot=folder("cas"),directory=folder("store"),host=createCasStoreV1({root:casRoot,policy:{...CAS_POLICY_V1,minAgeMs:0,partition:{lowUsedFraction:0.98,highUsedFraction:0.99,criticalUsedFraction:0.999}}});
 const store=await RemoteCacheStoreV1.open({directory,host,maximumBytes:2**30,maximumEntryBytes:2**22,maximumAgeMilliseconds:0});
 const intact=await publishEntryV1(store,"intact",2),partial=await publishEntryV1(store,"partial",2),dangling=await publishEntryV1(store,"dangling",2);
 await store.close();
 unlinkSync(host.objectPath(partial.hashes[1]!));
 for(const hash of dangling.hashes)unlinkSync(host.objectPath(hash));
 const context={root:folder("root"),environment:{SEMIO_CAS_ROOT:casRoot} as Readonly<Record<string,string|undefined>>,signal:new AbortController().signal,progress:async()=>{}};
 return {directory,intact,partial,dangling,context,host};
};

test("verify tells intact, partial and dangling entries apart from the files on disk, lists the damaged ones, and removes nothing without --repair",async()=>{
 const {directory,partial,dangling,context}=await world();
 const report=await verifyRemoteCacheV1(context,{repair:false,directory});
 expect(report).toMatchObject({version:1,directory,checked:3,intact:1,partial:1,dangling:1,repaired:0,cancelled:false});
 const path=(key:string)=>`main/ac/${key.slice(0,2)}/${key}`;
 expect([...report.examples].sort()).toEqual([partial.key,dangling.key].map(path).sort());
 expect(await verifyRemoteCacheV1(context,{repair:false,directory}),"a second look sees the same, nothing was removed").toMatchObject({checked:3,intact:1,partial:1,dangling:1});
});

test("--repair drops the partial and the dangling entry and nothing else, and the next look is clean",async()=>{
 const {directory,context}=await world();
 const report=await verifyRemoteCacheV1(context,{repair:true,directory});
 expect(report).toMatchObject({checked:3,intact:1,partial:1,dangling:1,repaired:2});
 const after=await verifyRemoteCacheV1(context,{repair:false,directory});
 expect(after).toMatchObject({checked:1,intact:1,partial:0,dangling:0,repaired:0,examples:[]});
});

test("a cancelled check says so and stops before the next entry",async()=>{
 const {directory,context}=await world(),controller=new AbortController();controller.abort();
 expect(await verifyRemoteCacheV1({...context,signal:controller.signal},{repair:false,directory})).toMatchObject({cancelled:true,checked:0});
});

test("the report reads in English and German, with the damaged examples and the cancellation",async()=>{
 const report={version:1 as const,directory:"/c",checked:3,intact:1,partial:1,dangling:1,repaired:0,cancelled:false,examples:["main/ac/k1"]};
 expect(remoteCacheVerifyTextV1("en",report)).toEqual(["Action results checked against the blob store: 3 (/c).","intact 1, partial 1, dangling 1, repaired 0.","damaged: main/ac/k1"]);
 expect(remoteCacheVerifyTextV1("de",{...report,cancelled:true})).toEqual(["Aktionsergebnisse gegen den Blob-Speicher geprüft: 3 (/c).","intakt 1, teilweise 1, hängend 1, repariert 0.","beschädigt: main/ac/k1","Die Prüfung wurde abgebrochen."]);
});

test("the command exits 1 on damage without --repair, 0 with it and when clean, 130 when cancelled, and prints the JSON report with --json",async()=>{
 const {directory,context}=await world(),lines:string[]=[];
 const run=(args:readonly string[],cancelled=false)=>runCacheLedgerCommandV1(["verify","--remote",...args],{workspace:"/w",environment:{SEMIO_LANGUAGE:"en"},write:line=>lines.push(line),verifyRemote:async control=>{const report=await verifyRemoteCacheV1({...context,signal:cancelled?AbortSignal.abort():context.signal},{repair:control.repair,directory});return {report,text:language=>remoteCacheVerifyTextV1(language,report)};}},ports());
 expect(await run(["--lang=en"])).toBe(1);expect(lines.at(-1)).toMatch(/^damaged: /u);expect(lines.some(line=>line.startsWith("intact 1, partial 1, dangling 1, repaired 0"))).toBe(true);
 lines.length=0;expect(await run(["--lang=de"])).toBe(1);expect(lines[1]).toBe("intakt 1, teilweise 1, hängend 1, repariert 0.");
 lines.length=0;expect(await run(["--json"])).toBe(1);expect(JSON.parse(lines.join("\n"))).toMatchObject({version:1,checked:3,partial:1,dangling:1});
 lines.length=0;expect(await run(["--repair","--lang=en"])).toBe(0);expect(lines.some(line=>line.startsWith("intact 1, partial 1, dangling 1, repaired 2"))).toBe(true);
 lines.length=0;expect(await run(["--lang=en"])).toBe(0);expect(lines.some(line=>line.startsWith("intact 1, partial 0, dangling 0, repaired 0"))).toBe(true);
 expect(await run(["--lang=en"],true)).toBe(130);
});
