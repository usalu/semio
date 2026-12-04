import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {KernelOriginalBootstrapStock,RootOriginalBootstrapOwner,originalBootstrapStockFromWire} from "../🟦️.ts";
import {OriginalOperationSource,originalOperationWorkerSource,originalReceiptFromWit,type OriginalWireReceipt} from "../../🟦️.ts";
import ts from "typescript";
import {OriginalBootstrapRootPort,RemoteOriginalBootstrapOwner} from "../📮️port/🟦️.ts";
import portSchema from "../📮️port/🧬️schema/🔣️.json";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";
import composition from "./🧫️fixtures/📋️composition.json";
import orderedReceipts from "./🧫️fixtures/ordered-receipts.json";
test("Actual original bootstrap keeps one pool through finite sibling draws and paid source close",()=>{
 expect(new Ajv({strict:true}).compile(schema)(fixture)).toBe(true);expect(new Ajv({strict:true}).compile(schema)(composition)).toBe(true);const bootstrap=new KernelOriginalBootstrapStock(originalBootstrapStockFromWire(fixture));const first=bootstrap.admit(),second=bootstrap.admit();expect(first.operation).toBe(1n);expect(second.operation).toBe(2n);expect(bootstrap.fuelRemaining).toBe(0);expect(()=>bootstrap.admit()).toThrow("kernel-resource-denied");let now=12000n;const source=new OriginalOperationSource(first,()=>now);const turn=source.issue();source.cancel();const receipt={input:turn.input,spent:{copiedItems:1,copiedBytes:3,retainedCapacityBytes:4,releasedBytes:5},workUnitsSpent:4};source.receive(receipt);now=12344n;const retry=source.issue();expect(retry.deadlineUs).toBe(12345n);expect(retry.cancelled).toBe(true);expect(retry.fuel).toBe(3);source.receive({input:retry.input,spent:{copiedItems:0,copiedBytes:0,retainedCapacityBytes:0,releasedBytes:0},workUnitsSpent:0});source.close();expect(bootstrap.closeStep({maximumItems:1,maximumCopyBytes:0,maximumCapacityBytes:0,maximumReleaseBytes:0,maximumDepth:1}).complete).toBe(false);expect(()=>bootstrap.returnClosed({...first},true)).toThrow("original-bootstrap.foreign-admission");bootstrap.returnClosed(first,true);bootstrap.returnClosed(second,true);expect(bootstrap.closeStep({maximumItems:0,maximumCopyBytes:0,maximumCapacityBytes:0,maximumReleaseBytes:0,maximumDepth:1}).complete).toBe(false);const closed=bootstrap.closeStep({maximumItems:1,maximumCopyBytes:0,maximumCapacityBytes:0,maximumReleaseBytes:0,maximumDepth:1});expect(closed.complete).toBe(true);expect(closed.spent.copiedItems).toBe(1);expect(()=>bootstrap.admit()).toThrow("original-bootstrap.closed");const db=new Database(":memory:");try{expect(db.query("SELECT ?-?-? AS remaining").get(fixture.stock.fuel,first.fuel,second.fuel)).toEqual({remaining:0});}finally{db.close();}
});

test("Actual emitted worker source preserves native origin, remaining receipt and unsupported ownership",async()=>{
 const emitted=originalOperationWorkerSource(),parsed=ts.createSourceFile("original-worker.js",emitted,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);expect((parsed as unknown as {parseDiagnostics:unknown[]}).parseDiagnostics).toEqual([]);const runtime=new Function(emitted+";return {OriginalOperationSource,originalTurnWit,originalReceiptFromWit}")() as {OriginalOperationSource:typeof OriginalOperationSource;originalTurnWit:(turn:import("../../🟦️.ts").OriginalOperationTurn)=>OriginalWireReceipt["input"];originalReceiptFromWit:typeof originalReceiptFromWit};const owner=new KernelOriginalBootstrapStock(originalBootstrapStockFromWire(fixture)),admission=owner.admit();let clockReads=0,now=12000n;const source=new runtime.OriginalOperationSource(admission,()=>{clockReads++;return now});expect(clockReads).toBe(1);const issued=source.issue(),input=runtime.originalTurnWit(issued);const native={input,spent:{copiedItems:1n,copiedBytes:3n,retainedCapacityBytes:4n,releasedBytes:5n},remaining:{maximumItems:19n,maximumCopyBytes:61n,maximumCapacityBytes:124n,maximumReleaseBytes:123n,maximumDepth:8n}};source.receive(runtime.originalReceiptFromWit(native,4n));now=12344n;const next=source.issue();expect(next.deadlineUs).toBe(12345n);expect(next.fuel).toBe(3);expect(next.input.grant.maximumCopyBytes).toBe(61);const bytes=Buffer.alloc(8);bytes.writeBigUInt64LE(input.operation);expect(bytes.readBigUInt64LE()).toBe(admission.operation);const bad={input:runtime.originalTurnWit(next),spent:{copiedItems:0n,copiedBytes:0n,retainedCapacityBytes:0n,releasedBytes:0n},remaining:{...native.remaining,maximumItems:18n}};expect(()=>source.receive(runtime.originalReceiptFromWit(bad,1n))).toThrow("receipt-refused");expect(source.receiptRefusal?.nativeReceipt).toBe(bad);expect(source.physicalSpent.workUnitsSpent).toBe(5);const raw={phase:"canonical-return",fields:{kind:"ui-patch-list",count:1n}};source.holdProducerRefusal(raw);expect(source.producerRefusal).toBe(raw);expect(()=>source.issue()).toThrow("source-not-ready");expect(()=>source.close()).toThrow("original-return-pending");
});

test("Actual async frame port draws from one root and receives original child deltas once",async()=>{
 expect(new Ajv({strict:true}).compile(portSchema)({kind:"original-stock-request",version:1,request:"1",command:"admit"})).toBe(true);const pool=new KernelOriginalBootstrapStock(originalBootstrapStockFromWire(fixture)),owner=new RootOriginalBootstrapOwner(pool);let parent!:OriginalBootstrapRootPort;const remote=new RemoteOriginalBootstrapOwner(request=>{void parent.receive(structuredClone(request))});parent=new OriginalBootstrapRootPort(owner,response=>remote.receiveResponse(structuredClone(response)));const first=await remote.admit(),second=await remote.admit();expect(pool.liveSources).toBe(2);expect(parent.heldAdmissions).toBe(2);expect(pool.fuelRemaining).toBe(0);await expect(remote.admit()).rejects.toThrow("kernel-resource-denied");const source=new OriginalOperationSource(first,()=>12000n),turn=source.issue(),receipt={input:turn.input,spent:{copiedItems:1,copiedBytes:3,retainedCapacityBytes:4,releasedBytes:5},workUnitsSpent:4};source.receive(receipt);await remote.receive(first,receipt);await expect(remote.receive(first,receipt)).rejects.toThrow("foreign-receipt");await expect(remote.returnClosed(first,false)).rejects.toThrow("source-held");source.close();await remote.returnClosed(first,true);await remote.returnClosed(second,true);expect(pool.liveSources).toBe(0);expect(parent.heldAdmissions).toBe(0);expect(pool.fuelRemaining).toBe(0);const db=new Database(":memory:");try{expect(db.query("SELECT ?-? AS remaining").get(first.fuel,receipt.workUnitsSpent)).toEqual({remaining:3})}finally{db.close()}
});

test("batch port validates each epoch and reports the accepted prefix",async()=>{
 const stock=new KernelOriginalBootstrapStock(originalBootstrapStockFromWire(fixture));let parent!:OriginalBootstrapRootPort;const remote=new RemoteOriginalBootstrapOwner(request=>{void parent.receive(structuredClone(request))});parent=new OriginalBootstrapRootPort(new RootOriginalBootstrapOwner(stock),response=>remote.receiveResponse(structuredClone(response)));const admission=await remote.admit();const source=new OriginalOperationSource(admission,()=>12000n);const receipts=[];for(let i=0;i<3;i++){const turn=source.issue();const receipt={input:turn.input,spent:{copiedItems:0,copiedBytes:0,retainedCapacityBytes:0,releasedBytes:0},workUnitsSpent:0};source.receive(receipt);receipts.push(receipt)}
 const schemaRequest={kind:"original-stock-request",version:1,request:"2",command:"receive-batch",operation:String(admission.operation),generation:String(admission.generation),receipts:receipts.map(receipt=>({...receipt,input:{...receipt.input,operation:String(receipt.input.operation),generation:String(receipt.input.generation),epoch:String(receipt.input.epoch)}}))};expect(new Ajv({strict:true}).compile(portSchema)(schemaRequest)).toBe(true);
 try{await remote.receiveBatch(admission,[receipts[0]!,receipts[1]!,receipts[1]!]);throw Error("expected refusal")}catch(error){expect((error as {acceptedPrefix:number}).acceptedPrefix).toBe(2)}
 await remote.receive(admission,receipts[2]!);source.close();await remote.returnClosed(admission,true);expect(stock.liveSources).toBe(0);
});


test("original issuer and worker mirror account the same ordered receipts", async () => {
  const validate = new Ajv({strict:true}).compile(portSchema);
  const stock = new KernelOriginalBootstrapStock(originalBootstrapStockFromWire(fixture));
  let parent!: OriginalBootstrapRootPort;
  const remote = new RemoteOriginalBootstrapOwner(request => { void parent.receive(structuredClone(request)); });
  parent = new OriginalBootstrapRootPort(new RootOriginalBootstrapOwner(stock), response => remote.receiveResponse(structuredClone(response)));
  const admission = await remote.admit();
  const mirror = new OriginalOperationSource(admission, () => 12000n);
  const database = new Database(":memory:");
  try {
    const oracle = database.query([
      "SELECT $items - SUM(json_extract(value, '$.receipt.spent.copiedItems')) AS maximumItems,",
      "$copy - SUM(json_extract(value, '$.receipt.spent.copiedBytes')) AS maximumCopyBytes,",
      "$capacity - SUM(json_extract(value, '$.receipt.spent.retainedCapacityBytes')) AS maximumCapacityBytes,",
      "$release - SUM(json_extract(value, '$.receipt.spent.releasedBytes')) AS maximumReleaseBytes,",
      "$fuel - SUM(json_extract(value, '$.receipt.workUnitsSpent')) AS fuel",
      "FROM json_each($receipts) WHERE key <= $index",
    ].join(" "));
    for (const [index, entry] of orderedReceipts.entries()) {
      expect(validate(entry)).toBe(true);
      const turn = mirror.issue();
      const raw = entry.receipt.input;
      const receipt = {
        ...entry.receipt,
        input: {...raw, operation:BigInt(raw.operation), generation:BigInt(raw.generation), epoch:BigInt(raw.epoch)},
      };
      expect(receipt.input).toEqual(turn.input);
      const foreign = {...receipt, input:{...receipt.input, grant:{...receipt.input.grant, maximumCopyBytes:0}}};
      await expect(remote.receive(admission, foreign)).rejects.toThrow("foreign-grant");
      expect(mirror.outstanding).toBe(true);
      expect(mirror.retainedRemaining).toEqual(turn.input.grant);
      expect(mirror.fuelRemaining).toBe(turn.fuel);
      expect(() => mirror.issue()).toThrow("source-not-ready");
      await remote.receive(admission, receipt);
      mirror.receive(receipt);
      const balance = oracle.get({
        $items:admission.grant.maximumItems, $copy:admission.grant.maximumCopyBytes,
        $capacity:admission.grant.maximumCapacityBytes, $release:admission.grant.maximumReleaseBytes,
        $fuel:admission.fuel, $receipts:JSON.stringify(orderedReceipts), $index:index,
      });
      const {fuel, ...retained} = balance as {fuel:number;maximumItems:number;maximumCopyBytes:number;maximumCapacityBytes:number;maximumReleaseBytes:number};
      expect(mirror.retainedRemaining).toEqual({...retained, maximumDepth:admission.grant.maximumDepth});
      expect(mirror.fuelRemaining).toBe(fuel);
      await expect(remote.receive(admission, receipt)).rejects.toThrow("foreign-receipt");
    }
    const last = mirror.issue();
    expect(last.fuel).toBe(0);
    const finalReceipt = {input:last.input, spent:{copiedItems:0,copiedBytes:0,retainedCapacityBytes:0,releasedBytes:0},workUnitsSpent:0};
    await remote.receive(admission, finalReceipt);
    mirror.receive(finalReceipt);
    mirror.close();
    await remote.returnClosed(admission, true);
    expect(stock.liveSources).toBe(0);
  } finally {
    database.close();
  }
});
