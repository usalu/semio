/** 📤️ Contract: only the chosen builder publishes; a worker of another root adopts a fetched half through the live checks, refuses a body that does not hash to the seal, a tampered receipt and a missing blob, and a cancelled publication leaves no seal.
 * @see ../🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdtempSync,readdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {fleetBlobStorePathV1,fleetFetchContextV1} from "../../../../../⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts";
import * as persist from "../../🟨️.mjs";
import {fetchFleetHalfV1,forgetFleetSealsV1,newestFleetSealV1,planReceiptDirectoryV1,publishSealedPlanV1,workerRowsV1} from "../🟦️.ts";

const roots:string[]=[],lab=()=>{const root=mkdtempSync(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!),"publish-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const rows=[{kind:"file",path:"/w/a.ts",fact:{size:1}}],format="f1",registryDigest="r1",workers=[{origin:"g1-big",liveness:"ready",totalMegabytes:65536},{origin:"g1-small",liveness:"ready",totalMegabytes:16384}];
const world=()=>{
 const store=lab(),builderRoot=lab(),workerRoot=lab(),context=fleetFetchContextV1({},undefined,{storeRoot:store,remote:undefined,now:()=>1797300000000});
 const base={format,registryDigest,half:"targets" as const};
 for(const owner of ["@w/a","@w/b"])persist.storeHalfV1({root:builderRoot,...base,owner,question:"q:"+owner,facts:{owner},rows});
 const publish=(overrides:Partial<Parameters<typeof publishSealedPlanV1>[0]>={})=>publishSealedPlanV1({context,root:builderRoot,format,registryDigest,sourceDigest:"s1",membershipDigest:"m1",origin:"g1-big",workers,...overrides});
 return {store,builderRoot,workerRoot,context,publish,base};
};

test("only the builder publishes, its blobs and seal land in the store layout, a second publication adds a receipt",async()=>{
 const {store,context,publish}=world();
 const refused=await publish({origin:"g1-small"});
 expect(refused).toMatchObject({published:false,reason:"not-builder"});expect(refused.text).toContain(" | ");
 expect(readdirSync(store)).toEqual([]);
 const progress:number[][]=[],done=await publish({progress:(a,b)=>progress.push([a,b])});
 expect(done).toMatchObject({published:true,owners:2});expect(progress).toEqual([[1,2],[2,2]]);
 const seal=newestFleetSealV1(context,format,registryDigest)!;
 expect(seal.owners.map(row=>row.owner)).toEqual(["@w/a","@w/b"]);
 for(const row of seal.owners)expect(createHash("sha256").update(readFileSync(fleetBlobStorePathV1(store,row.recordSha))).digest("hex")).toBe(row.recordSha);
 expect(readdirSync(planReceiptDirectoryV1(store,format)).length).toBe(1);
});

test("a fallback builder publishes when no worker is ready",async()=>{
 const {publish}=world();
 expect(await publish({origin:"g1-big",workers:[]})).toMatchObject({published:false,reason:"not-builder"});
 expect(await publish({origin:"g1-server",workers:[]})).toMatchObject({published:true});
});

test("a worker fetches a half from the fleet and adopts it only through the live checks",async()=>{
 const {workerRoot,context,publish,base}=world();
 await publish();forgetFleetSealsV1();
 const ask={...base,root:workerRoot,owner:"@w/a",question:"q:@w/a"};
 expect(await persist.adoptHalfV1({...ask,holds:()=>true})).toMatchObject({kind:"miss",reason:"absent"});
 const fetched=await fetchFleetHalfV1({context,...ask});
 expect(fetched).toMatchObject({kind:"fetched"});expect(fetched.text).toContain(" | ");
 expect(await persist.adoptHalfV1({...ask,holds:()=>false})).toMatchObject({kind:"miss",reason:"stale"});
 expect(await persist.adoptHalfV1({...ask,holds:()=>true})).toMatchObject({kind:"hit",facts:{owner:"@w/a"}});
 expect(await fetchFleetHalfV1({context,...ask,owner:"@w/zzz",question:"nope"})).toMatchObject({kind:"miss",reason:"seal-absent"});
});

test("a body that does not hash to the seal, a damaged receipt and a missing blob are refused",async()=>{
 const {store,workerRoot,context,publish,base}=world();
 await publish();
 const seal=newestFleetSealV1(context,format,registryDigest)!,row=seal.owners[0]!,ask={...base,root:workerRoot,owner:row.owner,question:row.question};
 writeFileSync(fleetBlobStorePathV1(store,row.recordSha),"{}");forgetFleetSealsV1();
 const damaged=await fetchFleetHalfV1({context,...ask});
 expect(damaged.kind).toBe("miss");expect(["corrupt","record-missing"]).toContain(damaged.reason!);
 rmSync(fleetBlobStorePathV1(store,row.recordSha),{force:true});forgetFleetSealsV1();
 expect(await fetchFleetHalfV1({context,...ask})).toMatchObject({kind:"miss",reason:"record-missing"});
 const directory=planReceiptDirectoryV1(store,format),[name]=readdirSync(directory),receipt=JSON.parse(readFileSync(join(directory,name!),"utf8"));
 receipt.owners[0].recordSha="9".repeat(64);writeFileSync(join(directory,name!),JSON.stringify(receipt));forgetFleetSealsV1();
 expect(newestFleetSealV1(context,format,registryDigest)).toBeUndefined();
 expect(await fetchFleetHalfV1({context,...ask})).toMatchObject({kind:"miss",reason:"seal-absent"});
});

test("a cancelled publication leaves blobs but no seal, and a store that is not open keeps the plan local",async()=>{
 const {store,context,publish}=world(),signal=new AbortController(),cause=Object.freeze({cancel:"publish"});
 await expect(publish({signal:signal.signal,progress:()=>signal.abort(cause)})).rejects.toBe(cause);
 expect(newestFleetSealV1(context,format,registryDigest)).toBeUndefined();
 const closed=fleetFetchContextV1({},undefined,{storeRoot:undefined,remote:undefined});
 expect(await publish({context:closed})).toMatchObject({published:false,reason:"no-store"});
 expect(store.length).toBeGreaterThan(0);
});

test("a retired ready worker is execute-only and the builder is the largest total memory among ready and execute-only workers",()=>{
 const rows=workerRowsV1([{origin:"m1",liveness:"ready",tree:"same",totalMegabytes:16384,availableMegabytes:9000},{origin:"m2",liveness:"ready",tree:"retired",totalMegabytes:65536,availableMegabytes:2000},{origin:"m3",liveness:"offline",tree:null,totalMegabytes:131072},{origin:"m4",liveness:"working",totalMegabytes:262144}]);
 expect(rows.map(row=>row.liveness)).toEqual(["ready","execute-only","offline","working"]);
 expect(persist.chooseBuilderV1(rows)).toBe("m2");
 expect(persist.chooseBuilderV1(rows.filter(row=>row.origin!=="m2"))).toBe("m1");
 expect(persist.chooseBuilderV1([])).toBe("g1-server");
});
