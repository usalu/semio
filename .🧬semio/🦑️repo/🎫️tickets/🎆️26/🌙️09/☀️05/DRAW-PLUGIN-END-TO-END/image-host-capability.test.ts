import {test,expect} from "bun:test";
import {applyRequestFileOpenEffect} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts";
const loan={operationId:"0000000000000013",generation:"0000000000000007",instanceId:1,documentId:"drawing",baseRevision:"0".repeat(64)};
const effect={requestFileOpen:{accept:"image/png",importAction:"importImage",multiple:false,args:{originalMedia:{loan,kind:1,maximumFileBytes:8388608}}}};
const base={loadedPlugins:[],isCurrentEffectOwner:()=>true,resolvedTargetViewState:undefined,effect,baseSession:{pluginId:"draw",instanceId:1},applyDeferredResponse:()=>{},selectedFileOperations:{},effectOwner:{browserActor:{}},core:{directBrowserActorForSession:()=>({})}};
test("direct actor rejects unsigned original ingress before opening a picker",async()=>{await expect(applyRequestFileOpenEffect(base as never)).rejects.toThrow("original-media.signed-ingress-unavailable");});
test("ordinary host requires its actual original ingress capability",async()=>{await expect(applyRequestFileOpenEffect({...base,effectOwner:{},core:{}} as never)).rejects.toThrow("original-media.host-unavailable");});

test("ordinary original ingress stays scoped to the captured owner",async()=>{
 const calls:number[]=[];
 const host={pluginId:"draw",openOriginalMediaIngress:(instance:number)=>{calls.push(instance);throw new Error("exchange-opened");}};
 const owner={plugin:host,session:{pluginId:"draw",instanceId:1}};
 const args={...base,loadedPlugins:[{handle:host}],effectOwner:owner,core:{}};
 for(const stale of [
  {...args,isCurrentEffectOwner:()=>false},
  {...args,effectOwner:{...owner,plugin:{...host}}},
  {...args,effectOwner:{...owner,session:{...owner.session,pluginId:"other"}}},
  {...args,effectOwner:{...owner,session:{...owner.session,instanceId:2}}},
 ]) await expect(applyRequestFileOpenEffect(stale as never)).resolves.toBeUndefined();
 expect(calls).toEqual([]);
 await expect(applyRequestFileOpenEffect(args as never)).rejects.toThrow("exchange-opened");
 expect(calls).toEqual([1]);
});
