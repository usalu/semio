import {shellFrameBytes} from "../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts";
import {shellFrameAnswersACaller} from "../../../🎯️targets/🧊️wgpu/🐚️plugin-bridge/🎛️contributions-and-effects/🟦️.ts";
import {test,expect} from "bun:test";
import {encodeAppCommand,encodeAppFrame} from "@semio-tech/framework/app-channel";
import {inspectEncodedAppCommand,encodedFrameReplySequence} from "./🟦️.ts";

test("replay coverage keeps its safe reply sequence and does not adopt typed operation faults",()=>{
 for(const seq of [1n,BigInt(Number.MAX_SAFE_INTEGER)]){
  const command=encodeAppCommand({ReplayCoverage:{seq,action:{kind:"begin",document:"doc",inspection:0n,frameCount:1,totalBytes:1n}}});
  expect(inspectEncodedAppCommand([command])).toMatchObject({seq:Number(seq),operation:"ReplayCoverage",adoptsTypedOperation:false});
  const frame=encodeAppFrame({ReplayCoverage:{in_reply_to:seq,reply:{kind:"begin",operation:1n,generation:2n}}});
  expect(encodedFrameReplySequence(frame)).toBe(Number(seq));
 }
 const unsafe=BigInt(Number.MAX_SAFE_INTEGER)+1n;
 const frame=encodeAppFrame({ReplayCoverage:{in_reply_to:unsafe,reply:{kind:"begin",operation:1n,generation:2n}}});
 expect(encodedFrameReplySequence(frame)).toBeNull();
});

test("a shard send-message routes the replay frame only to its addressed shell",()=>{
 const bytes=encodeAppFrame({ReplayCoverage:{in_reply_to:4n,reply:{kind:"begin",operation:4n,generation:1n}}});
 const effect={tag:"send-message",val:{target:{tag:"shell",val:7},payload:Array.from(bytes)}};
 const frame=shellFrameBytes(effect,7);expect(frame).toEqual(bytes);expect(shellFrameAnswersACaller(frame!)).toBe(true);expect(encodedFrameReplySequence(frame!)).toBe(4);expect(shellFrameBytes(effect,8)).toBeNull();
});
