import {test,expect} from "bun:test";
import {createHash} from "node:crypto";
import {resolve} from "node:path";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import cases from "./observed-promotion-r2-cases.json";
import schema from "./observed-promotion-r2.schema.json";
import {admitObservedPublication2} from "./promote-observed-jack-site";
import {releaseComponentPins} from "./verify-component-snapshot";
const h=(b:Uint8Array)=>createHash("sha256").update(b).digest("hex"),bytes=(x:unknown)=>Buffer.from(JSON.stringify(x));
const ids=["20261229T170000000Z-10-abcdef","20261229T170000000Z-11-abcdef","20261229T170000000Z-12-abcdef","20261229T170000000Z-13-abcdef","20261229T170000000Z-14-abcdef"],dig="1".repeat(64),site=resolve("fixture-site"),observerPath=resolve("fixture-observer.json"),workspace=process.cwd(),manifest=bytes({site:"0123456789abcdef"});
test("r2 promotion neutral schema",()=>expect(new Ajv({strict:false}).validate(schema,cases)).toBe(true));
for(const c of cases)test(c.case,()=>{
 const link={o12Run:ids[1],coreRun:ids[2],producerRun:ids[3]},source={sourceRoot:resolve("fixture-snapshot"),sourceSnapshotDigest:dig,parentRunId:ids[0],descriptorRunId:c.case==="reused-id"?ids[3]:ids[4],parentLogSha256:"2".repeat(64),parentRecordSha256:"3".repeat(64)},observer=bytes({schema:"semio.jack.browser-site-observer/v1",site,cwd:workspace,siteId:"0123456789abcdef",manifestSha256:c.case==="wrong-manifest"?"f".repeat(64):h(manifest),sourceSnapshotDigest:dig});
 const handoff={schema:c.case==="v1-schema"?"semio.jack.descriptor-site-handoff/v1":"semio.jack.descriptor-site-handoff/v2",site,observerReceipt:observerPath,observerReceiptSha256:c.case==="wrong-observer"?"f".repeat(64):h(observer),source,openingLink:link,openingEvidence:{descriptorDigest:c.case==="wrong-descriptor"?"f".repeat(64):dig,receipt:{coreRun:c.case==="wrong-core"?ids[4]:link.coreRun,o12Run:c.case==="wrong-o12"?ids[4]:link.o12Run},coreEvidence:{receipt:{priorRun:link.o12Run}}},releasePins:c.case==="wrong-pins"?[]:releaseComponentPins};
 let valid=true;try{admitObservedPublication2(bytes(handoff),observer,site,observerPath,manifest,workspace)}catch{valid=false}
 const db=new Database(":memory:");const q=db.query("select ? = ? and ? = ? and ? = ? and ? = ? and ? = ? and ? = ? and ? = ? and ? = ? as ok").get(handoff.schema,"semio.jack.descriptor-site-handoff/v2",handoff.openingEvidence.receipt.o12Run,link.o12Run,handoff.openingEvidence.receipt.coreRun,link.coreRun,handoff.openingEvidence.descriptorDigest,dig,handoff.releasePins.length,releaseComponentPins.length,handoff.observerReceiptSha256,h(observer),JSON.parse(observer.toString()).manifestSha256,h(manifest),new Set([source.parentRunId,source.descriptorRunId,...Object.values(link)]).size,5) as any;db.close();expect(Boolean(q.ok)).toBe(c.valid);expect(valid).toBe(c.valid);
});


test("r2 parent markers bind one complete selected cut",async()=>{const {r2ContinuationCutLines}=await import("./release-r2-cut"),{requireR2PromotionCutV1}=await import("./promote-observed-jack-site");const cut={oldPrepRun:"20261229T170000000Z-21-abcdef",landingRun:"20261229T170000000Z-22-abcdef",cancellationRun:"20261229T170000000Z-23-abcdef",editorRun:"20261229T170000000Z-24-abcdef",lockRun:"20261229T170000000Z-25-abcdef",preparationRun:"20261229T170000000Z-26-abcdef",managedRun:"20261229T170000000Z-27-abcdef"};const lines=r2ContinuationCutLines(cut),log=lines.join("\n")+"\n";expect(requireR2PromotionCutV1(log)).toEqual(cut);expect(()=>requireR2PromotionCutV1(log+lines[0]+"\n")).toThrow();expect(()=>requireR2PromotionCutV1(lines[1]+"\n")).toThrow();expect(()=>requireR2PromotionCutV1(log.replace(cut.oldPrepRun,"bad"))).toThrow()});
