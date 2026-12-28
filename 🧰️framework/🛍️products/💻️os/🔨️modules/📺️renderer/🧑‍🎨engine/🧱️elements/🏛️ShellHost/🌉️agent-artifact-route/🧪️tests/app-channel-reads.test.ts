import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import { createTurnOutcomeBroadcast, type TurnOutcome } from "@semio-tech/framework-kernel";
import { decodeAppCommand, encodeAppFrame } from "@semio-tech/framework-os";
import { adaptPluginHandle } from "../../../🔌️PluginRuntime/🔗️channel-adapter/🟦️.ts";
import { answerAgentGuestCallV1 } from "../📖️guest-calls/🟦️.ts";
import { shellAppFrameToJson } from "@semio-tech/framework/mcp/channel";

test("the live runtime reads the owned child heads through its app channel", async () => {
 const corpus = JSON.parse(readFileSync(new URL("../../../../../../🌉️mcp/🧪️tests/📖️shell-reads/🔣️.json",import.meta.url),"utf8"));
 const row=corpus.reads.find((entry:{kind:string})=>entry.kind==="readChildHeads");
 const broadcast=createTurnOutcomeBroadcast<TurnOutcome>(), calls:number[]=[];
 const lease={handle:{manifest:{pluginId:"test",label:"test",version:"1",apps:[],examples:[],workflows:[]},createApp:async()=>17,destroyApp:async()=>{},takeSegmentedDownloadChunk:async()=>undefined,enqueue:(id:number,events:readonly Uint8Array[])=>{
   calls.push(id);const cmd=decodeAppCommand(events[0]!);
   if (!("ReadChildHeads" in cmd)) throw Error("wrong command");
   const entries=row.answer.members.map((entry:{slot:string;childId:string;pack:number[]})=>({slot:entry.slot,child_id:entry.childId,dialect:"json",owner:"test",head_pack:entry.pack}));
   broadcast.push({instanceId:id,frames:[encodeAppFrame({ChildHeads:{in_reply_to:cmd.ReadChildHeads.seq,entries}})]});
 },outcomes:broadcast.stream,dispose:async()=>{}},release:async()=>{}};
 const handle=await adaptPluginHandle("test",lease);
 const id=await handle.createApp("fixture");
 try {
   const frame=await answerAgentGuestCallV1(handle,{pluginId:"test",instanceId:id,artifactRef:"test:fixture:17"},{kind:"readChildHeads"}, {cancelled:false});
   expect(shellAppFrameToJson(frame)).toEqual({version:1,...row.frame});
   expect(calls).toEqual([17]);
   if (!handle.readAppChildHeads) throw Error("missing child-head port");
   await expect(handle.readAppChildHeads(18)).rejects.toThrow("no channel");
 } finally {await handle.dispose()}
});

test("the live runtime reads the requested snapshot pack through its app channel", async () => {
 const corpus = JSON.parse(readFileSync(new URL("../../../../../../🌉️mcp/🧪️tests/📖️shell-reads/🔣️.json",import.meta.url),"utf8"));
 const row=corpus.reads.find((entry:{kind:string})=>entry.kind==="readSnapshotPack");
 const broadcast=createTurnOutcomeBroadcast<TurnOutcome>(), queries:unknown[]=[];
 const lease={handle:{manifest:{pluginId:"test",label:"test",version:"1",apps:[],examples:[],workflows:[]},createApp:async()=>17,destroyApp:async()=>{},takeSegmentedDownloadChunk:async()=>undefined,enqueue:(id:number,events:readonly Uint8Array[])=>{
   const cmd=decodeAppCommand(events[0]!);
   if (!("ReadState" in cmd)) throw Error("wrong command");
   queries.push(JSON.parse(new TextDecoder().decode(Uint8Array.from(cmd.ReadState.query))));
   broadcast.push({instanceId:id,frames:[encodeAppFrame({State:{in_reply_to:cmd.ReadState.seq,state:row.answer.bytes}})]});
 },outcomes:broadcast.stream,dispose:async()=>{}},release:async()=>{}};
 const handle=await adaptPluginHandle("test",lease);
 const id=await handle.createApp("fixture");
 try {
   const frame=await answerAgentGuestCallV1(handle,{pluginId:"test",instanceId:id,artifactRef:"test:fixture:17"},{kind:"readSnapshotPack",query:row.query},{cancelled:false});
   expect(shellAppFrameToJson(frame)).toEqual({version:1,...row.frame});
   expect(queries).toEqual([row.query]);
 } finally {await handle.dispose()}
});
