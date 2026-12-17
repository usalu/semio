import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import Ajv2020 from"ajv/dist/2020";
import stageSchema from"../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️restore/🧬️schema/📦️stage.json";
import captureSchema from"../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️restore/🧬️schema/📸️capture.json";
import cases from"./mounted-evidence.json";
import{readMountedRustEvidenceV1}from"../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️restore/🟦️.ts";
test("staged evidence matches independent schema and SQLite relation",()=>{const ajv=new Ajv2020({strict:false}),sv=ajv.compile(stageSchema),cv=ajv.compile(captureSchema),db=new Database(":memory:");for(const row of cases){expect(sv(row.stage)).toBe(true);expect(cv(row.capture)).toBe(true);const oracle=db.query("select (?1=?2 and ?3=?4 and ?5=?6) as accepted").get(row.stage.preservationReceiptSha256,row.captureHash,row.stage.size,row.expectedSize,row.stage.volumeUuid,row.expectedUuid) as{accepted:number};expect(Boolean(oracle.accepted)).toBe(row.valid);if(row.valid)expect(readMountedRustEvidenceV1(row.stage,row.capture,row.captureHash,row.expectedSize,row.expectedUuid).sha256).toBe(row.stage.sha256);else expect(()=>readMountedRustEvidenceV1(row.stage,row.capture,row.captureHash,row.expectedSize,row.expectedUuid)).toThrow();}db.close();});
