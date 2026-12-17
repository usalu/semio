import { expect, test } from "bun:test";
import protobuf from "protobufjs/minimal.js";
import { encodeAppCommand, decodeAppCommand } from "./🟦️.ts";
import { encodeAppFrame, decodeAppFrame } from "../🎞️frame-codec/🟦️.ts";
import fixture from "../../../🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🧪️tests/🧫️fixtures/projection-wire.json" with { type: "json" };
import type { AppCommandValue } from "../../🪢️wire-contracts/🟦️.ts";

test("projection commands preserve exact receipt words", () => {
 const receipt=fixture.receipt, command:AppCommandValue={BeginProjectionCapture:{seq:1n,receipt,maximum_bytes:1000000n}};
 const varint=(value:bigint):number[]=>{const out:number[]=[];do{let byte=Number(value&127n);value>>=7n;if(value)byte|=128;out.push(byte)}while(value);return out};
 const words=Array.from({length:4},(_,i)=>receipt.slice(i*8,i*8+8).reduce((word,byte,j)=>word|(BigInt(byte)<<BigInt(j*8)),0n));
 const oracle=[44,...varint(1n),...words.flatMap(varint),...varint(1000000n)];
 const writer=protobuf.Writer.create().uint32(44).uint64("1");for(const word of words)writer.uint64(word.toString());writer.uint64("1000000");
 const encoded=encodeAppCommand(command);expect([...encoded]).toEqual([...writer.finish()]);expect([...encoded]).toEqual(oracle);expect(Buffer.from(encoded).toString("hex")).toBe(fixture.beginHex);expect(decodeAppCommand(encoded)).toEqual(command);
});

test("projection status and page enforce bounds", () => {
 const ready={ProjectionCaptureStatus:{in_reply_to:2n,operation:1n,state:2,completed:3n,total:3n,receipt:fixture.receipt,fault:[]}};
 const page={ProjectionCapturePage:{in_reply_to:3n,operation:1n,offset:0n,data:[7,8,9],terminal:true}};
 expect(decodeAppFrame(encodeAppFrame(ready))).toEqual(ready);expect(decodeAppFrame(encodeAppFrame(page))).toEqual(page);
 expect(()=>encodeAppFrame({ProjectionCaptureStatus:{...ready.ProjectionCaptureStatus,receipt:[]}})).toThrow();
 expect(()=>encodeAppCommand({ReadProjectionCapturePage:{seq:3n,operation:1n,offset:0n,maximum_bytes:65537}})).toThrow();
});

