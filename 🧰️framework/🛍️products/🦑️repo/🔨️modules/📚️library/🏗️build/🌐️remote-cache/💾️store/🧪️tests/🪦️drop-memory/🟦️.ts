/** 🪦️ Contract: a key the retention dropped is remembered (and survives a restart), so a later lookup can be told apart from one of a key that was never stored; a key that was never dropped is not. */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {rm} from "node:fs/promises";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {CAS_POLICY_V1} from "../../../../🗄️cas/🧬️schema/🟦️.ts";
import {createCasGuardV1} from "../../../../🗄️cas/🚦️guard/🟦️.ts";
import {createCasStoreV1} from "../../../../🗄️cas/🗃️store/🟦️.ts";
import {RemoteCacheStoreV1} from "../../🟦️.ts";
import {publishEntryV1} from "../🧰️entries.ts";

const scratch:string[]=[],directory=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`rcache-drop-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const retention={minimumAgeMilliseconds:0,targetHours:48,consistencyBatch:100,dropLogBytes:1048576};

test("a dropped action result is remembered across a restart, a kept and a never stored one are not",async()=>{
 const root=directory("cas"),policy={...CAS_POLICY_V1,minAgeMs:0,partition:{lowUsedFraction:0.98,highUsedFraction:0.99,criticalUsedFraction:0.999}};
 const guard=createCasGuardV1({root,policy,partition:()=>({partition:"drop-memory-fixture",totalBytes:2**40,freeBytes:2**39})}),host=createCasStoreV1({root,policy,guard}),store=directory("store");
 const open=()=>RemoteCacheStoreV1.open({directory:store,host,maximumBytes:2**30,maximumEntryBytes:2**22,maximumAgeMilliseconds:0,graceMilliseconds:50,blobBoundBytes:()=>2**30,retention});
 const first=await open(),lost=await publishEntryV1(first,"alpha"),kept=await publishEntryV1(first,"beta");
 expect(first.recentlyDropped("main","ac",lost.key)).toBe(false);
 await rm(host.objectPath(lost.hashes[0]!));
 await first.collect();
 expect(await first.read("main","ac",lost.key)).toBeUndefined();
 expect(first.recentlyDropped("main","ac",lost.key)).toBe(true);
 expect(first.recentlyDropped("main","ac",kept.key)).toBe(false);
 expect(first.recentlyDropped("main","ac","0".repeat(64))).toBe(false);
 await first.close();
 const again=await open();
 expect(again.recentlyDropped("main","ac",lost.key)).toBe(true);
 expect(again.recentlyDropped("main","ac",kept.key)).toBe(false);
 await again.close();
});
