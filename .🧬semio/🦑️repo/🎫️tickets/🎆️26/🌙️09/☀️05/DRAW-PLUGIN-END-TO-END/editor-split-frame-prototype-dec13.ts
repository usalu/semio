/** 🧪️ Ticket prototype: verify and iterate stable canvas layers with sparse frame patches. */
import { windowResourceTextDigest } from "@semio-tech/ui-contract/window-resource";
type RecordValue = { id?: string; [key: string]: unknown };
type Patch = { id: string; transform?: number[]; segments?: unknown[] };
type Frame = { kind: "canvas-frame-v1"; baseHash: string; leading: RecordValue[]; patches: Patch[]; trailing: RecordValue[] };
const obj=(x: unknown): x is Record<string,any> => x!==null && typeof x==="object" && !Array.isArray(x);
const pair=(x: unknown) => Array.isArray(x) && x.length===2 && x.every(Number.isFinite);
const segment=(x: unknown) => {
 if(!obj(x)) return false;
 switch(x.kind) {
  case "move": case "line": return pair(x.to);
  case "quad": return pair(x.to) && pair(x.ctrl);
  case "cubic": return pair(x.to) && pair(x.ctrl1) && pair(x.ctrl2);
  case "arc": return pair(x.to) && [x.rx,x.ry,x.rotation].every(Number.isFinite) && typeof x.largeArc==="boolean" && typeof x.sweep==="boolean";
  case "close": return true;
  default: return false;
 }
};
const records=(x: unknown): x is RecordValue[] => Array.isArray(x) && x.every(obj);
export class SplitFramePrototype {
 private base?: {text:string; hash:string; layers:RecordValue[]; ids:Map<string,number>};
 public baseParses=0;
 prepare(text:string, verifiedHash:string, overlayText:string) {
  if(!/^[a-f0-9]{16}$/u.test(verifiedHash)) return undefined;
  if(this.base?.text!==text || this.base.hash!==verifiedHash) {
   if(windowResourceTextDigest([text])!==verifiedHash) return undefined;
   let value: unknown; try { value=JSON.parse(text); } catch {return undefined;}
   if(!records(value)) return undefined;
   const ids=new Map<string,number>();
   for(const l of value) if(typeof l.id==="string") ids.set(l.id,(ids.get(l.id)??0)+1);
   this.base={text,hash:verifiedHash,layers:value,ids}; this.baseParses++;
  }
  const base=this.base;
  let overlay: unknown; try {overlay=JSON.parse(overlayText);} catch{return undefined;}
  if(records(overlay)) return {kind:"array", layers: function*(){yield* base.layers;yield* overlay as RecordValue[];}};
  if(!obj(overlay) || overlay.kind!=="canvas-frame-v1" || overlay.baseHash!==verifiedHash || !records(overlay.leading) || !records(overlay.trailing) || !Array.isArray(overlay.patches) || Object.keys(overlay).some(k=>!["kind","baseHash","leading","patches","trailing"].includes(k))) return undefined;
  const patches=new Map<string,Patch>();
  for(const p of overlay.patches) {
   if(!obj(p) || typeof p.id!=="string" || base.ids.get(p.id)!==1 || patches.has(p.id) || Object.keys(p).some(k=>!["id","transform","segments"].includes(k)) || (p.transform===undefined && p.segments===undefined)) return undefined;
   if(p.transform!==undefined && (!Array.isArray(p.transform) || p.transform.length!==6 || !p.transform.every(Number.isFinite))) return undefined;
   if(p.segments!==undefined && (!Array.isArray(p.segments) || !p.segments.every(segment))) return undefined;
   patches.set(p.id,p as Patch);
  }
  const frame=overlay as Frame;
  return {kind:"frame",layers:function*(){yield* frame.leading;for(const layer of base.layers){const patch=typeof layer.id==="string" ? patches.get(layer.id) : undefined;yield patch ? {...layer,...(patch.transform===undefined?{}:{transform:patch.transform}),...(patch.segments===undefined?{}:{segments:patch.segments})} : layer;}yield* frame.trailing;}};
 }
}
