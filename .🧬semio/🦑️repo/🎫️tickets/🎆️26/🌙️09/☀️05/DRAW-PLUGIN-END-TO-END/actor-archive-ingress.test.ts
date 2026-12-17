import {expect,test} from "bun:test";
import Ajv2020 from "ajv/dist/2020.js";
import {wireHostEffect} from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts";
import {encodeBrowserActorHostEffectV1} from "../../../../../../../🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/📤️publication/🟦️.ts";
import {ReservationTurnEffects} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📤️turn-effects/🟦️.ts";
import {dispatchOpenedFiles} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎞️media-import/🟦️.ts";
import {IMPORT_CHUNK_BYTES} from "../../../../../../../🧰️framework/🔨️modules/🎠️kernel/🗄️file-open-import/🟦️.ts";
import {originalMediaCrossing,originalMediaRequest} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/original-media-wire.ts";
const fixture=await Bun.file(new URL("actor-archive-ingress.json",import.meta.url)).json();
const schema=await Bun.file(new URL("actor-archive-ingress.schema.json",import.meta.url)).json();
const sharp=(await import(Bun.resolveSync("sharp",process.cwd()+"/✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs"))).default;

test("actor closed effect set refuses the operation-bound archive on both paths",async()=>{
 expect(new Ajv2020({strict:true}).compile(schema)(fixture)).toBe(true);
 const effect={tag:"load-operation-document",val:{origin:fixture.origin,docPack:fixture.docPack,spr:fixture.spr}};
 const normalized=wireHostEffect(effect);
 expect(normalized.operationOrigin).toEqual({receiver:0,operation:19n,generation:7n,sequence:0,attempt:1});
 expect(normalized.tag).toBe("load-document");
 expect(()=>encodeBrowserActorHostEffectV1(effect)).toThrow("unsupported host effect load-operation-document");
 expect(()=>encodeBrowserActorHostEffectV1({tag:normalized.tag,val:normalized.val})).toThrow("unsupported host effect load-document");
 const router=new ReservationTurnEffects({session:{}} as never);
 const turn={status:{tag:"idle"},effects:[effect]};
 await expect(router.routeTurnEffects(turn as never)).rejects.toThrow("unsupported effect");
 const mode={kind:"app-command",sequence:1,frames:0,commit:null,refusals:[],hostEffects:[],historyPatches:[]};
 await expect(router.routeTurnEffects(turn as never,mode as never)).rejects.toThrow("unsupported host effect load-operation-document");
});

test("original media begin carries name and MIME only under the exact loan",()=>{
 const loan={operationId:"0000000000000013",generation:"0000000000000007",instanceId:1,documentId:"drawing",baseRevision:"0".repeat(64)};
 const request=originalMediaRequest({loan,kind:1,maximumFileBytes:8_388_608},1);
 const frame={kind:"begin" as const,loan,name:"Café.png",mediaType:"image/png",byteLength:128};
 const crossing=originalMediaCrossing(request,1n,9n,128,frame);
 expect(crossing.events).toHaveLength(1);
 expect(crossing.events[0]!.payload.control).toEqual({tag:"begin",val:{name:"Café.png",mediaType:"image/png"}});
 expect(()=>originalMediaCrossing(request,1n,9n,128,{...frame,loan:{...loan,generation:"0000000000000008"}})).toThrow("changed-request");
});

test("ordinary picker preserves a small PNG but splits larger image payloads",async()=>{
 for(const row of fixture.pngCases){
  const raw=Buffer.alloc(row.width*row.height*4);let state=0x9e3779b9;
  for(let i=0;i<raw.length;i++){state^=state<<13;state^=state>>>17;state^=state<<5;raw[i]=row.noise?(state>>>0)&255:[22,211,167,255][i%4]!;}
  const png=await sharp(raw,{raw:{width:row.width,height:row.height,channels:4}}).png().toBuffer();
  expect(await sharp(png).ensureAlpha().raw().toBuffer()).toEqual(raw);
  const data=`data:image/png;base64,${png.toString("base64")}`, calls:Array<{action:string;args:Record<string,unknown>}>=[];
  if(row.overCap){expect(Math.ceil(data.length/IMPORT_CHUNK_BYTES)).toBeGreaterThan(128);continue;}
  await dispatchOpenedFiles([{name:"fixture.png",contents:data}],"importImage",false,async(action,args)=>{calls.push({action,args:args??{}});},undefined,undefined,{parentId:null,insertIndex:null});
  expect(calls.every(call=>call.action==="importImage")).toBe(true);
  expect(calls.length>1).toBe(row.multi);
  expect(calls.map(call=>call.args.payload).join("")).toBe(data);
  if(row.multi){
   expect(calls[0]!.args.chunkCount).toBe(calls.length);
   expect(String(calls[1]!.args.payload).startsWith("data:image/png;base64,")).toBe(false);
   const first=Buffer.from(String(calls[0]!.args.payload).split(",")[1]!,"base64");
   await expect(sharp(first).ensureAlpha().raw().toBuffer()).rejects.toThrow();
  }else expect(calls[0]!.args.payload).toBe(data);
 }
});
