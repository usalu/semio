import { expect, test } from "bun:test";
import { Buffer } from "node:buffer";
import { JSDOM } from "jsdom";
import { createTurnOutcomeBroadcast } from "@semio-tech/framework-kernel";
import { encodeAppFrame } from "@semio-tech/framework-os";
import { TypedOperationRouter, typedOperationRoutersByActor } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/📬️typed-result/🟦️.ts";
import { adaptPluginHandle } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🔗️channel-adapter/🟦️.ts";
import { applyDownloadMediaExportEffect } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📤️export-effects/🟦️.ts";
import fixture from "../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️svg-file/🧪️tests/🔣️.json";

test("the matching SVG terminal alone carries its retained resource to the real host sink", async () => {
  const format=fixture.formats.find(row=>row.id===fixture.default)!;
  const svg='<svg xmlns="http://www.w3.org/2000/svg"><rect width="30" height="10"/></svg>';
  const bytes=new TextEncoder().encode(svg), instance=17, operation=91n, generation=4n, actor="svg-terminal-fixture";
  const payload=Buffer.from(JSON.stringify([format.filename,format.mediaType,"identity",bytes.length]));
  const body=Buffer.alloc(30); body.writeUInt32LE(instance,0); body.writeBigUInt64LE(operation,4); body.writeBigUInt64LE(generation,12); body.writeUInt32LE(0,20); body[24]=0; body[25]=9; body.writeUInt32LE(payload.length,26);
  const page={tag:"send-message",val:{target:{tag:"shell",val:String(instance)},payload:Array.from(Buffer.concat([Buffer.from("semio.typed-operation-page.v1\0"),body,payload]))}};
  const router=new TypedOperationRouter(()=>{}), call=router.open("export",false), broadcast=createTurnOutcomeBroadcast<any>();
  typedOperationRoutersByActor.set(actor,router);
  const reads: bigint[]=[];
  const raw={manifest:{id:"fixture",apps:[]},createApp:async()=>instance,destroyApp:async()=>{},takeSegmentedDownloadChunk:async(_id:number,id:bigint)=>{reads.push(id);return reads.length===1?bytes:undefined;},enqueue:()=>{},outcomes:broadcast.stream,dispose:async()=>{}};
  const adapted=await adaptPluginHandle("svg-fixture",{handle:raw as never,release:async()=>{}},()=>actor);
  const original={document:globalThis.document,window:globalThis.window,create:URL.createObjectURL};
  let blob:Blob|undefined, clicks=0;
  try {
    await adapted.createApp("app.demo");
    const seen:any[]=[];const unsubscribe=adapted.subscribeOperationCompletions(instance,completion=>seen.push(completion));
    await call.accept([page] as never);call.close();
    for(const [index,id] of [operation+1n,operation,operation].entries()) {
      broadcast.push({instanceId:instance,frames:[encodeAppFrame({OperationCompleted:{operation:id,revision:1n,ui_scope:[],history_patch:[]}})]});
      for(let tick=0;tick<64&&seen.length<=index;tick++)await Promise.resolve();
    }
    expect(seen).toHaveLength(3);
    expect(seen.map(item=>item.requestedEffects.length)).toEqual([0,1,0]);
    const anchor={style:{},click:()=>{clicks++},remove:()=>{}};
    globalThis.document={createElement:()=>anchor,body:{appendChild:()=>{}}} as never;
    globalThis.window={setTimeout:()=>0} as never;
    URL.createObjectURL=(value:Blob)=>{blob=value;return "blob:test-svg";};
    await applyDownloadMediaExportEffect({
      segmentedDownloadAbortRef:{current:new AbortController()},uiLocaleRef:{current:"en"},
      showTransientNoticeRef:{current:()=>{}},isCurrentEffectOwner:()=>true,
      effect:seen[1].requestedEffects[0],baseSession:{pluginId:"procedural",instanceId:instance},effectOwner:{plugin:adapted},
    } as never);
    expect(reads).toEqual([operation,operation]);expect(clicks).toBe(1);
    expect((anchor as any).download).toBe(format.filename);
    const result=await blob!.text();
    const dom=new JSDOM(result,{contentType:"image/svg+xml"});
    expect(dom.window.document.querySelector("rect")?.getAttribute("width")).toBe("30");
    expect(dom.window.document.querySelector("rect")?.getAttribute("height")).toBe("10");
    dom.window.close();unsubscribe();
  } finally {
    URL.createObjectURL=original.create;globalThis.document=original.document;globalThis.window=original.window;
    router.closeAll();typedOperationRoutersByActor.delete(actor);
  }
});
