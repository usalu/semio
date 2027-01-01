import assert from "node:assert/strict";
import { test } from "bun:test";
import fixture from "./📋️clipboard-source.json" with { type: "json" };
import { assertClipboardSourceImageV1, clipboardFixturePngV1, denyClipboardAccessProbeV1 } from "./📋️clipboard-source.mjs";
import { runInNewContext } from "node:vm";

const accepted=clipboardFixturePngV1(fixture.accept);
const declined=clipboardFixturePngV1(fixture.discard);
const uri=bytes=>"data:image/png;base64,"+bytes.toString("base64");
const saved=bytes=>({ layers:[{kind:"image",imageKey:"fixture"}], assets:{
 fixture:{mediaType:"image/png",source:{kind:"inline",data:bytes.toString("base64")}},
} });

test("the clipboard evidence verifies saved and embedded source pixels",async()=>{
 assert.deepEqual(await assertClipboardSourceImageV1(saved(accepted.bytes),[uri(accepted.bytes)],accepted),{
  width:fixture.width,height:fixture.height,bytes:accepted.bytes.length,
 });
});

test("cancelled clipboard payload cannot satisfy the later image oracle",async()=>{
 await assert.rejects(assertClipboardSourceImageV1(saved(declined.bytes),[uri(declined.bytes)],accepted),/source pixels/);
 await assert.rejects(assertClipboardSourceImageV1(saved(accepted.bytes),[uri(declined.bytes)],accepted),/embedded bytes/);
 await assert.rejects(assertClipboardSourceImageV1({layers:[]},[],accepted),/Exactly one/);
});

test("the browser clipboard probe keeps text writes pending until explicitly settled", async () => {
  const page = { navigator: {}, DOMException };
  runInNewContext(`(${denyClipboardAccessProbeV1.toString()})()`, page);
  const clipboard = page.navigator.clipboard, probe = page.__drawClipboardAccess;
  const svg = "<svg xmlns='http://www.w3.org/2000/svg'/>";
  await assert.rejects(clipboard.writeText(svg), { name: "NotAllowedError" });
  probe.holdText = true;
  const denied = clipboard.writeText(svg);
  assert.equal(probe.pendingText.text, svg);
  probe.pendingText.settle(false);
  await assert.rejects(denied, { name: "NotAllowedError" });

  let settled = false;
  const accepted = clipboard.writeText(svg).then(() => { settled = true; });
  await Promise.resolve();
  assert.equal(settled, false);
  probe.pendingText.settle(true);
  await accepted;
  assert.equal(settled, true);
  assert.equal(probe.pendingText, null);
  assert.equal(probe.writes, 3);
});
