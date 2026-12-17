/** 🧷️ Admit a complete canvas overlay only with current paged lane proofs. */
import { surfaceSceneLaneText, utf8ByteLength } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🚚️surface-scene-lanes/🟦️.ts";
const prefix="framework.scene.canvas2d.";
type Proof={readonly hash:string;readonly bytes:number;readonly identity:string;readonly windowId:string;readonly surfaceKey:string;readonly surfaceId:unknown;readonly store:unknown};
export function canvasFrameHandoff(record:any,store:any,texts:ReadonlyMap<string,string>,verified:ReadonlyMap<string,Proof>) {
 const layers=verified.get(prefix+"layers"),sources=verified.get(prefix+"rasterSources");
 if(!layers || !sources || layers.store!==store || sources.store!==store || layers.windowId!==sources.windowId || !layers.windowId || layers.surfaceId!==record.id || sources.surfaceId!==record.id || layers.surfaceKey!==record.key || sources.surfaceKey!==record.key || !texts.has(prefix+"layers") || !texts.has(prefix+"rasterSources")) return undefined;
 const state=store.getState(), roots=(record.children??[]).map((id:any)=>state.nodes.get(id)).filter((node:any)=>node?.key===prefix+"overlayLayers");
 if(roots.length!==1) return undefined;
 const root=roots[0],stack=[...(root.children??[])],seen=new Set();
 while(stack.length){const id=stack.pop();if(seen.has(id) || seen.size>=16384)return undefined;seen.add(id);const child=state.nodes.get(id);if(!child || !["container","text"].includes(child.component.type))return undefined;stack.push(...(child.children??[]));}
 const wire=surfaceSceneLaneText(state,root),at=wire.indexOf("\n");
 if(at<1) return undefined;
 const header=wire.slice(0,at),payload=wire.slice(at+1);
 if(header!==String(utf8ByteLength(payload)))return undefined;
 let value:unknown;try{value=JSON.parse(payload);}catch{return undefined;}
 if(!Array.isArray(value) && (!value || typeof value!=="object" || (value as any).kind!=="canvas-frame-v1" || (value as any).baseHash!==layers.hash))return undefined;
 return {baseHash:layers.hash,overlayText:payload,identity:layers.identity,windowId:layers.windowId,surfaceKey:record.key,surfaceId:record.id};
}
