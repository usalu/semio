import assert from "node:assert/strict";
import { test } from "bun:test";
import fixture from "./📋️clipboard-source.json" with { type: "json" };
import { assertClipboardSourceImageV1, clipboardFixturePngV1 } from "./📋️clipboard-source.mjs";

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
