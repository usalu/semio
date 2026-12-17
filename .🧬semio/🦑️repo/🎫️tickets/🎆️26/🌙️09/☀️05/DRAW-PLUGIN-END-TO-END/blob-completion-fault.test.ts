import { expect, test } from "bun:test";
import Ajv from "ajv";
import { decodePackValue, decodePackWire, packUInt } from "@semio-tech/framework/packs";
const { completeBlobPagePollEffect } = await import(new URL("./🗑️generated/blob-completion-fault/source.ts", import.meta.url).href);
const baseline = await import(new URL("./🗑️generated/blob-completion-fault/baseline.ts", import.meta.url).href);
const root = new URL("../../../../../../../", import.meta.url);
const schema = await Bun.file(new URL("🧰️framework/🔨️modules/⚠️diagnostic/🧬️schema/🎛️controlled/🔣️.json", root)).json();
const validate = new Ajv({ strict: false }).compile({ ...schema, $ref: "#/$defs/Fault" });
const empty = { copiedItems: 0, copiedBytes: 0, retainedCapacityBytes: 0, releasedBytes: 0 };
test("blob and archive failures cross the closed typed Fault wire", async () => {
 const signal = new AbortController().signal;
 const rows = [
  { effect: {tag:"blob-write",val:{req:31n,params:{bytes:[],mediaType:[]}}}, code:"raster.blob-page-write", message:"Blob page effect has no owner" },
  { effect: {tag:"blob-load",val:{req:32n,params:{hash:"0".repeat(64)}}}, code:"raster.blob-page-read", message:"Blob page effect has no owner" },
  { effect: {tag:"invoke-extension",val:{req:33n,params:{extensionId:"semio.framework",capability:"document-archive.blob-plan",payload:new TextEncoder().encode("{}")}}}, code:"document-archive.blob-plan", message:"archive.blob-plan.owner" },
 ];
 for (const row of rows) {
  const reply=await completeBlobPagePollEffect("missing-actor",row.effect,signal);
  expect(reply.payload.req).toBe(row.effect.val.req);
  expect(reply.payload.outcome.tag).toBe("fault");
  const bytes=Uint8Array.from(reply.payload.outcome.val);
  const decoded=decodePackWire(bytes) as Record<string,unknown>;
  expect(decoded).toEqual({origin:"os",severity:"error",code:row.code,message:row.message,retryable:false,retainedProgress:empty});
  expect(validate(decoded)).toBe(true);
  const packed=decodePackValue(bytes) as {retainedProgress:Record<string,unknown>};
  for (const value of Object.values(packed.retainedProgress)) expect(value).toEqual(packUInt(0n));
 }
});
test("the held completion omitted a required retained progress object", async () => {
 const reply=await baseline.completeBlobPagePollEffect("missing-actor",{tag:"blob-load",val:{req:7n,params:{hash:"0".repeat(64)}}},new AbortController().signal);
 expect(reply.payload.outcome.tag).toBe("fault");
 const decoded=decodePackWire(Uint8Array.from(reply.payload.outcome.val)) as Record<string,unknown>;
 expect(decoded.retainedProgress).toBeUndefined();expect(validate(decoded)).toBe(false);
});
test("an aborted blob write remains aborted instead of fabricating a completion", async () => {
 const controller=new AbortController();controller.abort();
 await expect(completeBlobPagePollEffect("missing",{tag:"blob-write",val:{req:1n,params:{bytes:[],mediaType:[]}}},controller.signal)).rejects.toThrow();
});
