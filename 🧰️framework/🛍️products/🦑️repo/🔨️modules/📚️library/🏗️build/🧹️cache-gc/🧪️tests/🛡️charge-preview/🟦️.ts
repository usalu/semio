import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{mkdtempSync,readFileSync,rmSync,writeFileSync,existsSync,symlinkSync,linkSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{inspectProductsChargeV1}from"../../🛡️charge-preview/🟦️.ts";
import{machineUsesV1}from"../../🏃️runner/🟦️.ts";
import{cacheLedgerV1}from"../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import{machinePolicyV1,planMachineBudgetV1}from"../../../../⚡️caching/💾️storage/🧾️ledger/🎚️machine/🟦️.ts";

test("read-only charge inspection distinguishes stale, current and unknown",async()=>{
 const cases=JSON.parse(readFileSync(new URL("../🧫️fixtures/🧾️charge-preview.json",import.meta.url),"utf8")),directory=mkdtempSync(join(tmpdir(),"charge-preview-")),db=new Database(":memory:");
 try{db.run("create table observed(name text, status text, expected text)");for(const row of cases){const file=join(directory,"products.json");rmSync(file,{force:true});if(row.receipt)writeFileSync(file,JSON.stringify(row.receipt));const before=existsSync(file)?readFileSync(file,"utf8"):null;let reads=0;const actual=await inspectProductsChargeV1(file,row.expected,{run:async fn=>{reads++;return fn();}});expect(actual.status,row.name).toBe(row.status);expect(reads).toBe(1);expect(existsSync(file)?readFileSync(file,"utf8"):null).toBe(before);db.run("insert into observed values(?,?,?)",row.name,actual.status,row.status);}expect(db.query("select count(*) as n from observed where status != expected").get()).toEqual({n:0});}finally{db.close();rmSync(directory,{recursive:true,force:true});}
});

test("persistent state is owned, measured and never offered for eviction",()=>{
 const fixture=JSON.parse(readFileSync(new URL("../🧫️fixtures/🗃️state-budget.json",import.meta.url),"utf8")),ledger=cacheLedgerV1(),policy=machinePolicyV1(),area=ledger.areas.find(area=>area.id===fixture.partition),store=policy.stores.find(store=>store.id===fixture.partition);
 expect(area).toMatchObject({kind:"partition",root:"native",directory:"b/s",partition:"state",managed:{owner:"image"}});expect(area?.recreate).toBeUndefined();expect(store).toMatchObject({partition:"state",protected:true});
 const report={partitions:[{id:fixture.partition,kind:"partition",directory:"/nonexistent",usedBytes:fixture.usedBytes,envelopeBytes:fixture.capacityBytes,capacityBytes:fixture.capacityBytes}],roots:[]} as unknown as Parameters<typeof machineUsesV1>[0],use=machineUsesV1(report).find(row=>row.id===fixture.partition)!;
 expect(use).toMatchObject({usedBytes:fixture.usedBytes,evictableBytes:fixture.evictableBytes});
 const floor=policy.stores.reduce((sum,row)=>sum+row.floorBytes,0),plan=planMachineBudgetV1({totalBytes:floor,hostFreeBytes:0,uses:[{...use,usedBytes:fixture.capacityBytes,evictableBytes:fixture.capacityBytes}]},policy).stores.find(row=>row.id===fixture.partition)!;expect(plan.evictBytes).toBe(0);expect(plan.blockedBytes).toBeGreaterThan(0);expect(plan.resizeToBytes).toBeNull();
});

test("read-only charge inspection refuses linked receipts",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"charge-link-")),file=join(directory,"products.json"),target=join(directory,"target");try{writeFileSync(target,JSON.stringify({version:1,allocation:"a".repeat(32),owner:"repository:products-store",bytes:1073741824}));symlinkSync(target,file);expect((await inspectProductsChargeV1(file,2147483648,{run:async fn=>fn()})).status).toBe("unknown");rmSync(file);linkSync(target,file);expect((await inspectProductsChargeV1(file,2147483648,{run:async fn=>fn()})).status).toBe("unknown");}finally{rmSync(directory,{recursive:true,force:true});}
});
