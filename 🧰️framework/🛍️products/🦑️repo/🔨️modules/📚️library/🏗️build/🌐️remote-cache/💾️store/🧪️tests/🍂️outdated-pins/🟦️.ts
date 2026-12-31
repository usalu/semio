/** 🍂️ Contract: a staleness policy that only counts (`dry-run`) never costs a result its contents: the blobs of outdated results stay pinned after the current ones, survive the sweep of unreferenced blobs and are the first to lose their pin when the bound is short; a policy that enforces retires them. */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {existsSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {CAS_POLICY_V1} from "../../../../🗄️cas/🧬️schema/🟦️.ts";
import {createCasStoreV1} from "../../../../🗄️cas/🗃️store/🟦️.ts";
import {collectCasV1} from "../../../../🗄️cas/🧹️collector/🟦️.ts";
import {readCasPinsV1} from "../../../../🗄️cas/📌️pins/🟦️.ts";
import {slotIdV1} from "../../../../🪢️slots/🟦️.ts";
import {declareV1,openTreeDigestsV1} from "../../../🏷️retention/🍂️staleness/🟦️.ts";
import {RemoteCacheStoreV1} from "../../🟦️.ts";
import {bodyV1,noiseV1,sha256V1} from "../🧰️entries.ts";

const BLOCK=4096,scratch:string[]=[],directory=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`rcache-outdated-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const sha=(text:string)=>createHash("sha256").update(text).digest("hex"),sleep=(milliseconds:number)=>new Promise<void>(done=>{setTimeout(done,milliseconds);});

async function world(mode:"dry-run"|"enforce"){
 const tree=directory("tree"),cas=directory("cas"),policy={...CAS_POLICY_V1,minAgeMs:0,partition:{lowUsedFraction:0.98,highUsedFraction:0.99,criticalUsedFraction:0.999}},host=createCasStoreV1({root:cas,policy}),bound={value:undefined as number|undefined};
 writeFileSync(join(tree,"a.rs"),"a v2");
 const store=await RemoteCacheStoreV1.open({directory:directory("store"),host,maximumBytes:2**30,maximumEntryBytes:2**22,maximumAgeMilliseconds:0,graceMilliseconds:60,blobBoundBytes:()=>bound.value,staleness:{mode,tree:await openTreeDigestsV1(tree),examples:5,recheckMilliseconds:0,manifestNames:["unit.json"]}});
 const put=async(key:string,source:string)=>{const bytes=noiseV1(key,BLOCK);await store.put("main","nx",key,bodyV1(bytes),{mode:"keep",declaredLength:bytes.length,slot:{slot:slotIdV1("rust-unit",[key,"build","",""]),declaration:declareV1({kind:"rust-unit",toolchain:sha("t1"),sources:[{path:"a.rs",sha256:sha(source)}],externs:[]})}});await sleep(3);return sha256V1(bytes);};
 const current=await put("current","a v2"),outdated=await put("outdated","a v1");
 await sleep(120);await store.collect();
 return {store,host,bound,current,outdated,sweep:()=>collectCasV1({root:cas,policy,areas:[],unreferencedOnly:true}),pins:async()=>[...(await readCasPinsV1(cas,Date.now())).keys()].sort()};
}

test("dry-run: an outdated result is counted, stays pinned and survives the sweep with its contents",async()=>{
 const {store,host,current,outdated,sweep,pins}=await world("dry-run");
 expect(store.stalenessStatus()?.stale).toMatchObject({edited:1});
 expect(await pins()).toEqual([current,outdated].sort());
 await sweep();
 for(const hash of [current,outdated])expect(existsSync(host.objectPath(hash)),hash).toBe(true);
 expect(await store.read("main","nx","outdated")).toBeDefined();
 await store.close();
});

test("dry-run: when the bound holds one blob only, the outdated result loses its pin although it is the newer one",async()=>{
 const {store,bound,current,pins}=await world("dry-run");
 bound.value=1.5*BLOCK;
 expect(await store.pinLive()).toBe(1);
 expect(await pins()).toEqual([current]);
 await store.close();
});

test("dry-run: over the bound the outdated result goes before the current one, although it is the newer one",async()=>{
 const {store,bound,current,pins}=await world("dry-run");
 bound.value=1.5*BLOCK;await store.collect();
 expect(await store.read("main","nx","outdated")).toBeUndefined();expect(await store.read("main","nx","current")).toBeDefined();
 expect(await pins()).toEqual([current]);
 await store.close();
});

test("enforce: an outdated result is retired and its contents leave, the current one stays",async()=>{
 const {store,host,current,outdated,sweep,pins}=await world("enforce");
 await sweep();
 expect(await store.read("main","nx","outdated")).toBeUndefined();
 expect(await pins()).toEqual([current]);
 expect(existsSync(host.objectPath(outdated))).toBe(false);expect(existsSync(host.objectPath(current))).toBe(true);
 await store.close();
});
