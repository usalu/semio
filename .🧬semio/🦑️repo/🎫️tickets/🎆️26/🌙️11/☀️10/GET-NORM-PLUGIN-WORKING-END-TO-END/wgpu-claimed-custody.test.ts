import { expect, test } from "bun:test";
import { Buffer } from "node:buffer";
import Ajv from "ajv";
import { resolve } from "node:path";
const root = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge");
const { WgpuTypedOperationDrive, subscribeWgpuDownloads, takeWgpuDownloads, completeWgpuDownload, retireWgpuDownloads } = await import(resolve(root, "🧾️typed-operations-and-handle/🟦️.ts"));
const fixtureRoot = resolve(root, "../../../🧱️elements/🔌️PluginRuntime/🧪️tests/🧫️fixtures");
const fixture = await Bun.file(resolve(fixtureRoot, "📥️typed-download.json")).json();
const schema = await Bun.file(resolve(fixtureRoot, "📥️typed-download.schema.json")).json();
function page(lane: number, encoding: string | null) {
 const body = Buffer.alloc(30), payload = Buffer.from(JSON.stringify(["box.ifc", "application/ifc", encoding, 2048]));
 body.writeUInt32LE(7, 0); body.writeBigUInt64LE(41n, 4); body.writeBigUInt64LE(3n, 12); body.writeUInt32LE(0,20); body[24]=0; body[25]=lane; body.writeUInt32LE(payload.length,26);
 return {tag:"send-message",val:{target:{tag:"shell",val:"7"},payload:Array.from(Buffer.concat([Buffer.from("semio.typed-operation-page.v1\0"),body,payload]))}};
}
test("WGPU retains claimed metadata and publishes once before terminal", async () => {
 expect(new Ajv({ strict: true }).validate(schema, fixture)).toBe(true);
 const drive = new WgpuTypedOperationDrive(7); const received:number[]=[];
 const unsubscribe = subscribeWgpuDownloads(7, () => received.push(7));
 const turn = {status:"more-work", uiPatches:[], effects:[page(9, "semio-claimed-handle-v1")], deferredEvents:0};
 await drive.observe([turn]);
 expect(received).toEqual([7]);
 expect(takeWgpuDownloads(7)).toMatchObject([{operation:41n,effect:{val:{data:"41",encoding:"semio-claimed-handle-v1:3:2048"}}}]);
 expect(takeWgpuDownloads(7)).toEqual([]);
 unsubscribe(); retireWgpuDownloads(7);
});


test("WGPU ordinary custody waits for the matching completion", async () => {
 const drive = new WgpuTypedOperationDrive(7);
 const turn = {status:"more-work", uiPatches:[], effects:[page(9, "identity")], deferredEvents:0};
 await drive.observe([turn]);
 expect(takeWgpuDownloads(7)).toEqual([]);
 completeWgpuDownload(7, 42n);
 expect(takeWgpuDownloads(7)).toEqual([]);
 completeWgpuDownload(7, 41n);
 expect(takeWgpuDownloads(7)).toMatchObject([{operation:41n,effect:{val:{data:"41"}}}]);
 completeWgpuDownload(7, 41n);
 expect(takeWgpuDownloads(7)).toEqual([]);
 retireWgpuDownloads(7);
});


test("foreign page never creates an acknowledgement even on retry", async () => {
 const drive = new WgpuTypedOperationDrive(8);
 const turn = {status:"more-work", uiPatches:[], effects:[page(9, "identity")], deferredEvents:0};
 await expect(drive.observe([turn])).rejects.toThrow("wgpu-download.owner-mismatch");
 expect(drive.takeAcknowledgements()).toEqual([]);
 await expect(drive.observe([turn])).rejects.toThrow("wgpu-download.owner-mismatch");
 expect(drive.takeAcknowledgements()).toEqual([]);
 retireWgpuDownloads(8);
});
