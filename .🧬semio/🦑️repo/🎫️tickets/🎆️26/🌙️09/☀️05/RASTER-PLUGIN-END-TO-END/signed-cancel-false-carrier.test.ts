import {test,expect} from "bun:test";
import {resolve} from "node:path";
import {BrowserActorActionMailboxV1} from "@semio-tech/framework/browser-bundle/action-handoff/requests";
import {BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION,parseBrowserActorActionResultV1} from "@semio-tech/framework/browser-bundle/action-handoff";
const root=process.cwd();
const {encodeAppFrame}=await import(resolve(root,"🧰️framework/🔨️modules/🧾️app-channel/🎞️frame-codec/🟦️.ts"));
const {encodePackValue,decodePackValue}=await import(resolve(root,"🧰️framework/🔨️modules/🎁️packs/🟦️.ts"));
const {decodeBrowserActorCommandPublicationV1}=await import(resolve(root,"🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/📤️publication/🟦️.ts"));
const {browserActorAppCommandV1}=await import(resolve(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧩️actor-wire-helpers/🟦️.ts"));

test("the actual signed publication drops matching false and rejects a foreign sequence",()=>{
  const seq=7,frame=(value:boolean|null)=>encodeAppFrame({Invocation:{in_reply_to:seq,output:Array.from(encodePackValue(value)),diagnostics:[],ui_scope:[],history_patch:[],messages:[],mutations:Array.from(encodePackValue([])),inverse_group:Array.from(encodePackValue({invocationId:"cancelTypedOperation:0",mutations:[],inverseMutations:[],memberEdits:[]}))}});
  expect(decodePackValue(encodePackValue(false))).toBe(false);
  const refused=decodeBrowserActorCommandPublicationV1(frame(false),seq),ordinary=decodeBrowserActorCommandPublicationV1(frame(null),seq);
  expect(refused).toEqual(ordinary);
  expect(refused.kind).toBe("invocation");expect("output" in refused).toBe(false);
  expect(()=>decodeBrowserActorCommandPublicationV1(frame(false),seq+1)).toThrow("foreign frame");
});

test("actual mailbox rejects an unrecognized disposition and mismatched owner before settling",async()=>{
  const owner={scope:{spaceId:"space-a",documentId:"doc-a"},verifiedSurfaceId:"raster-editor",appChannelVersion:BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION,activationGeneration:"1",instanceId:0,surfaceRevision:1};
  let sent:any;const mailbox=new BrowserActorActionMailboxV1(request=>{sent=request;},1000);
  const invocation={address:{pluginId:"raster",appId:"s.raster.raster@1/*#editor",modeId:"editor",windowInstanceId:"raster-composite",windowKindId:"raster-composite",actionId:"cancelTypedOperation"},arguments:{operationId:"000000000000001c",generation:"0000000000000001"}};
  const pending=mailbox.dispatchCommand(owner,invocation as never,{} as never);
  const fields={package:{pluginId:"raster"},surface:{appId:"s.raster.raster@1/*#editor",windowKindId:"raster-composite"}} as never;
  expect(browserActorAppCommandV1(sent,fields,new Set(["raster-composite"])).actionId).toBe("cancelTypedOperation");
  expect(()=>browserActorAppCommandV1(sent,{package:{pluginId:"foreign"},surface:{appId:"s.raster.raster@1/*#editor",windowKindId:"raster-composite"}} as never,new Set(["raster-composite"]))).toThrow("owner mismatch");
  const result={kind:"browser-actor-action-result",scope:sent.scope,verifiedSurfaceId:sent.verifiedSurfaceId,appChannelVersion:sent.appChannelVersion,activationGeneration:sent.activationGeneration,instanceId:sent.instanceId,surfaceRevision:sent.surfaceRevision,actionSequence:sent.actionSequence,outcome:"guest-applied",mutationCount:0,commit:null,hostEffects:[],historyPatches:[]};
  expect(()=>parseBrowserActorActionResultV1({...result,output:false})).toThrow();
  expect(mailbox.settle({...result,output:false})).toBe(false);
  for(const foreign of [{activationGeneration:"2"},{instanceId:1},{actionSequence:sent.actionSequence+1},{scope:{...sent.scope,documentId:"foreign"}},{surfaceRevision:sent.surfaceRevision+1},{verifiedSurfaceId:"foreign"}])expect(mailbox.settle({...result,...foreign})).toBe(false);
  expect(mailbox.settle(result)).toBe(true);const accepted=await pending;expect("output" in accepted).toBe(false);expect(mailbox.settle(result)).toBe(false);mailbox.close("done");
});
