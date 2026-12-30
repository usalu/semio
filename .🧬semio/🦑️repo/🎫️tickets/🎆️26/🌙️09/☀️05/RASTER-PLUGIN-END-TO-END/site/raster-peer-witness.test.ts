import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {createHash} from "node:crypto";
import fixture from "./raster-peer-witness.fixture.json";
import {storedIdsV1,latestStatusV1,trackedCoverageV1,trackedArchiveReceiptV1} from "./raster-peer-witness";

test("durability evidence is exact to the requested document and stored event",()=>{
 const rows=fixture.rows;
 using db=new Database(":memory:");
 const oracle=db.query("SELECT DISTINCT ids.value AS id FROM json_each(?) AS rows, json_each(rows.value, \x27$.event.ids\x27) AS ids WHERE json_extract(rows.value, \x27$.kind\x27) = \x27event\x27 AND json_extract(rows.value, \x27$.documentId\x27) = ? AND json_extract(rows.value, \x27$.event.kind\x27) = \x27documentEditsStored\x27 ORDER BY id").all(JSON.stringify(rows),fixture.document) as {id:string}[];
 expect(oracle.map(row=>row.id)).toEqual(fixture.expected);
 expect([...storedIdsV1(rows,"doc")]).toEqual(["a","c"]);expect(latestStatusV1(rows,"doc")?.pendingMutations).toBe(1);
 expect([...storedIdsV1(rows,"missing")]).toEqual([]);expect(latestStatusV1(rows,"missing")).toBeUndefined();
});

test("malformed matching stored evidence fails rather than asserting durability",()=>{
 expect(()=>storedIdsV1([{kind:"event",documentId:"doc",event:{kind:"documentEditsStored",ids:["a",7]}}],"doc")).toThrow();
});

test("tracked coverage requires a preceding exact owner and applied receipt with every requested ID",()=>{
 const notice={kind:"event",documentId:"doc",clientInstanceId:"client",archiveReceiptId:7,archiveNeedsEditProof:true,event:{kind:"documentArchiveReplaced"}};
 const receipt={kind:"document-archive-application-receipt",documentId:"doc",clientInstanceId:"client",receiptId:7,status:"applied",coveredLocalEditIds:["a","b"]};
 const row=(direction:string,value:any)=>({direction,value});
 expect(trackedCoverageV1([row("out",notice),row("in",receipt)],"doc",["a","b"])).toBe(true);
 expect(trackedArchiveReceiptV1([row("out",notice),row("in",receipt)],"doc")).toEqual(receipt);
 expect(trackedArchiveReceiptV1([row("in",receipt),row("out",notice)],"doc")).toBeUndefined();
 const archive=Uint8Array.of(1,2),digest=createHash("sha256").update(archive).digest("hex"),withArchive={...notice,event:{...notice.event,archive}};
 expect(trackedCoverageV1([row("out",withArchive),row("in",receipt)],"doc",["a"],digest)).toBe(true);
 expect(trackedCoverageV1([row("out",withArchive),row("in",receipt)],"doc",["a"],"0".repeat(64))).toBe(false);
 expect(trackedArchiveReceiptV1([row("out",withArchive),row("in",receipt)],"doc","0".repeat(64))).toBeUndefined();
 const unavailable={...receipt,status:"unavailable",coveredLocalEditIds:[]};
 const negative=[row("out",withArchive),row("in",unavailable)];
 expect(trackedArchiveReceiptV1(negative,"doc",digest,"unavailable")).toEqual(unavailable);
 expect(trackedArchiveReceiptV1(negative,"doc",digest)).toBeUndefined();
 expect(trackedCoverageV1(negative,"doc",["a"],digest)).toBe(false);
 const split=[row("out",withArchive),row("in",{...receipt,coveredLocalEditIds:["a"]}),row("out",{...withArchive,archiveReceiptId:8}),row("in",{...receipt,receiptId:8,coveredLocalEditIds:["b"]})];
 expect(trackedCoverageV1(split,"doc",["a","b"],digest)).toBe(false);

 for(const bad of [{...receipt,status:"unavailable"},{...receipt,receiptId:8},{...receipt,documentId:"other"},{...receipt,clientInstanceId:"other"},{...receipt,coveredLocalEditIds:["a"]}])expect(trackedCoverageV1([row("out",notice),row("in",bad)],"doc",["a","b"])).toBe(false);
 expect(trackedCoverageV1([row("in",receipt),row("out",notice)],"doc",["a"])).toBe(false);
 expect(trackedCoverageV1([row("out",{...notice,archiveNeedsEditProof:undefined}),row("in",receipt)],"doc",["a"])).toBe(false);
});

test("tracked receipt fixture agrees with an independent SQLite owner and order join",()=>{
 using db=new Database(":memory:");
 const sql=`SELECT ids.value AS id FROM json_each(?) sent JOIN json_each(?) ack ON CAST(sent.key AS INTEGER)<CAST(ack.key AS INTEGER) JOIN json_each(ack.value, '$.value.coveredLocalEditIds') ids WHERE json_extract(sent.value, '$.direction')='out' AND json_extract(ack.value, '$.direction')='in' AND json_extract(sent.value, '$.value.archiveNeedsEditProof')=1 AND json_extract(ack.value, '$.value.status')='applied' AND json_extract(sent.value, '$.value.documentId')=json_extract(ack.value, '$.value.documentId') AND json_extract(sent.value, '$.value.clientInstanceId')=json_extract(ack.value, '$.value.clientInstanceId') AND json_extract(sent.value, '$.value.archiveReceiptId')=json_extract(ack.value, '$.value.receiptId') ORDER BY id`;
 const oracle=db.query(sql).all(JSON.stringify(fixture.tracked),JSON.stringify(fixture.tracked)) as {id:string}[];
 expect(oracle.map(row=>row.id)).toEqual(fixture.trackedExpected);expect(trackedCoverageV1(fixture.tracked,fixture.document,fixture.trackedExpected)).toBe(true);
});
