import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {chmodSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {checkoutSnapshotBaseV1,checkoutSnapshotProtocolV1,observeCheckoutSourceDigestV1,withCheckoutSnapshotV1} from "../🟦️.ts";
import fixture from "./exact-capture.json" with {type:"json"};

test("an expected checkout digest must match before publishing a worker-local generation",async()=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;
 if(!output)throw Error("Ticket output required");
 const root=realpathSync(mkdtempSync(join(output,"c-"))),origin=join(root,"origin"),worker=join(root,"worker");
 mkdirSync(origin);mkdirSync(worker);
 const environment={SEMIO_LANGUAGE:"en",SEMIO_LAND_CACHE:join(root,"s")},observation={now:()=>Date.now()+60_000,sleep:async()=>{},sleepSync:()=>{}};
 const request={entries:["source"],environment,observation,settle:false as const,omitGeneratedOutputs:true};
 try{
  writeFileSync(join(origin,"source"),fixture.requested);
  const expected=await observeCheckoutSourceDigestV1({...request,workspace:origin});
  await expect(withCheckoutSnapshotV1({...request,workspace:origin,expectedDigest:expected,settle:async({stage})=>{writeFileSync(join(stage,"source"),"settled bytes\n");return ["source"];}},async()=>{})).rejects.toThrow("process.build.exact-checkout-generation-required");
  expect(await withCheckoutSnapshotV1({...request,workspace:origin},async snapshot=>snapshot.digest)).toBe(expected);
  const workerBase=checkoutSnapshotBaseV1(worker,environment);
  const stored=()=>readdirSync(workerBase,{withFileTypes:true}).filter(entry=>entry.isDirectory()&&!entry.name.startsWith(".")).map(entry=>entry.name);
  using db=new Database(":memory:");
  const oracle=db.query<{matches:number},[string,string]>("SELECT CAST(?1 AS BLOB)=CAST(?2 AS BLOB) AS matches");
  for(const row of fixture.cases){
   expect(Boolean(oracle.get(row.contents,fixture.requested)?.matches),row.name).toBe(row.publish);
   writeFileSync(join(worker,"source"),row.contents);
   let entered=false;
   const run=withCheckoutSnapshotV1({...request,workspace:worker,expectedDigest:expected,retention:{retained:0,maximumTotalBytes:0}},async snapshot=>{
    entered=true;
    expect(snapshot.digest).toBe(expected);
    expect(JSON.parse(readFileSync(join(snapshot.root,checkoutSnapshotProtocolV1().receiptName),"utf8")).origin).toBe(worker);
    return snapshot.id;
   });
   if(row.publish){const id=await run;expect(stored()).toEqual([id]);}
   else {
    const previous=stored();
    await expect(run).rejects.toThrow("process.build.exact-checkout-generation-required");
    expect(stored()).toEqual(previous);
    expect(readdirSync(workerBase).some(name=>name.startsWith(".t"))).toBe(false);
   }
   expect(entered,row.name).toBe(row.publish);
  }
  const before=stored();
  await expect(withCheckoutSnapshotV1({...request,workspace:worker,expectedDigest:"bad"},async()=>{})).rejects.toThrow("process.build.a-sha-256-digest-of-64-lowercase");
  expect(stored()).toEqual(before);
  const file=join(workerBase,before[0]!,"source");
  chmodSync(file,0o644);
  writeFileSync(file,"tampered\n");
  writeFileSync(join(worker,"source"),fixture.requested);
  await expect(withCheckoutSnapshotV1({...request,workspace:worker,expectedDigest:expected},async()=>{})).rejects.toThrow("process.build.exact-checkout-generation-required");
  expect(readFileSync(file,"utf8")).toBe("tampered\n");
  expect(stored()).toEqual(before);
 }finally{rmSync(root,{recursive:true,force:true});}
},30_000);

