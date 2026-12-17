import { expect, test } from "bun:test";
import { BrowserActorActionMailboxV1 } from "./typed-download-signed-mailbox-dec13";
const owner = { scope: {spaceId:"s",documentId:"d"}, verifiedSurfaceId:"surface", appChannelVersion:25 as const, activationGeneration:"7", instanceId:0, surfaceRevision:1 };
const token = {receiver:0, operation:"18446744073709551615", generation:"9", sequence:2, attempt:3};
test("full identity and operation must match before a typed action settles", async () => {
 let sent: any;
 const box = new BrowserActorActionMailboxV1(x => { sent = x; });
 const pending = box.typedDownload(owner,"retire",token);
 const base = {...sent,kind:"browser-actor-action-result",outcome:"guest-applied",mutationCount:0,commit:null,hostEffects:[],historyPatches:[]};
 delete base.payload;
 const receipt = {...base,typedDownload:{origin:token,action:"retire",result:{tag:"accepted"}}};
 expect(box.settle({...receipt,typedDownload:{...receipt.typedDownload,origin:{...token,attempt:4}}})).toBe(false);
 expect(box.settle({...receipt,typedDownload:{...receipt.typedDownload,action:"read"}})).toBe(false);
 expect(box.settle(receipt)).toBe(true);
 expect(await pending).toEqual(receipt.typedDownload);
});
