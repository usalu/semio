//! 🔬️ Bound diagnostics to the exact R12 shell response; no saved artifact changes.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import type { BrowserContext } from "playwright";
const file="chunk-CRGEaRyu.js", hash="f197a85e76ebb79131f80aacc85241c0beab8036d8725bcec5c9902fb5df2a72";
const hooks: readonly (readonly [string,string])[] = [
 ["e.activation?.assertActive();const r=await(e.activation?e.activation.turn(e.events,n,e.commandPage):qY().turn(t,e.events,n,e.commandPage));e.activation?.assertActive();", 'e.activation?.assertActive();const traceActorMap=globalThis.__traceActors??=new Map,traceActor=traceActorMap.get(t)??(traceActorMap.set(t,traceActorMap.size+1),traceActorMap.size),traceId=globalThis.__turnSerial=(globalThis.__turnSerial??0)+1;globalThis.__turnRecent??=[];globalThis.__turnRecent.push({id:traceId,actor:traceActor,phase:"begin",events:e.events.map(x=>x.kind),at:performance.now()});globalThis.__turnRecent.splice(0,Math.max(0,globalThis.__turnRecent.length-12));globalThis.__copyInvoked&&console.warn("[CLIPJOB] worker-turn-start",traceActor,traceId,e.events.map(x=>x.kind).join(","),performance.now());const r=await(e.activation?e.activation.turn(e.events,n,e.commandPage):qY().turn(t,e.events,n,e.commandPage));globalThis.__turnRecent.push({id:traceId,actor:traceActor,phase:"end",at:performance.now()});globalThis.__turnRecent.splice(0,Math.max(0,globalThis.__turnRecent.length-12));globalThis.__copyInvoked&&console.warn("[CLIPJOB] worker-turn-end",traceActor,traceId,performance.now());e.activation?.assertActive();'],
 ["if(E.has(B)){M.add(B);return}E.add(B);", 'if(E.has(B)){globalThis.__copyInvoked&&console.warn("[CLIPJOB] drain-already-active",B,performance.now());M.add(B);return}E.add(B);'],
 ["Z=>Nd(G,async()=>(W.assertActive(),Hb(G,await f(G,[],{lane:\"UserVisible\",activation:W}),", 'Z=>Nd(G,async()=>(globalThis.__copyInvoked&&console.warn("[CLIPJOB] drain-lane-admitted",B,globalThis.__traceActors?.get(G),performance.now()),W.assertActive(),Hb(G,await (async()=>{globalThis.__copyInvoked&&console.warn("[CLIPJOB] guest-turn-start",B,performance.now());const t=await f(G,[],{lane:"UserVisible",activation:W});globalThis.__copyInvoked&&console.warn("[CLIPJOB] guest-turn-end",B,performance.now());return t})(),'],
 ["L=async B=>{const U=()=>!s.disposing&&!a.has(B)&&l.has(B);", 'L=async B=>{globalThis.__copyInvoked&&console.warn("[CLIPJOB] drain-enter",B,globalThis.__traceActors?.get(l.get(B)),performance.now());const U=()=>!s.disposing&&!a.has(B)&&l.has(B);'],
 ["R(),q+=1;const se=K.observe(J||ee.effects.length>0);", 'R(),q+=1;globalThis.__copyInvoked&&(q<=5||q%128===0||ya(ee.status)!=="more-work"||ee.effects.length>0)&&console.warn("[CLIPJOB] drain",B,q,ya(ee.status),ee.effects.map(x=>x.tag).join(","),ue.length,performance.now());const se=K.observe(J||ee.effects.length>0);'],
 ["finally{E.delete(B),R(),M.delete(B)}},F=async(B,U,$,K,q,J,G)=>", 'finally{globalThis.__copyInvoked&&console.warn("[CLIPJOB] drain-exit",B,q,performance.now());E.delete(B),R(),M.delete(B)}},F=async(B,U,$,K,q,J,G)=>'],
 ["te=async(X,Q,ie,fe,be,we,le,he)=>{const Se=N(ie,fe);", 'te=async(X,Q,ie,fe,be,we,le,he)=>{const Se=N(ie,fe);globalThis.__copyInvoked&&console.warn("[CLIPJOB] reserved-start",X,String(fe),performance.now());'],
 ["const ae=await o.stepJob(ie,fe,G);if(ae.status!==\"running\")", 'const ae=await o.stepJob(ie,fe,G);if(globalThis.__copyInvoked){globalThis.__copySteps=(globalThis.__copySteps??0)+1;if(globalThis.__copySteps<=5||globalThis.__copySteps%512===0||ae.status!=="running")console.warn("[CLIPJOB] reserved-step",String(fe),globalThis.__copySteps,ae.status,ae.progress?.byteLength??0,performance.now())}if(ae.status!=="running")'],
 ["V(X,Me.effects,we,\"job-completion\",le,ie,he?fe:void 0),", 'globalThis.__copyInvoked&&console.warn("[CLIPJOB] delivery",String(fe),be.status,performance.now()),V(X,Me.effects,we,"job-completion",le,ie,he?fe:void 0),'],
 ["settle(a,l){const c=r(a,l.instanceId,l.operation);", 'settle(a,l){const c=r(a,l.instanceId,l.operation);globalThis.__clipRecent??=[];globalThis.__clipRecent.push({key:c,op:String(l.operation),instance:l.instanceId});globalThis.__clipRecent.splice(0,Math.max(0,globalThis.__clipRecent.length-32));globalThis.__copyTrace&&l.instanceId===globalThis.__copyTrace.instance&&console.warn("[CLIPJOB] settle",c,performance.now());'],
 ["wait(a,l,c,d){if(c===void 0)return Promise.resolve(null);const u=r(a,l,c),f=s.get(u);", 'wait(a,l,c,d){if(c===void 0)return Promise.resolve(null);const u=r(a,l,c),f=s.get(u);globalThis.__copyTrace&&String(c)===globalThis.__copyTrace.op&&console.warn("[CLIPJOB] wait",u,Boolean(f),o.size,o.has(u),Boolean(d?.aborted),performance.now());'],
 ["m=()=>p(null),g=rHe(i(a,l),c,m);", 'm=()=>{globalThis.__copyTrace&&String(c)===globalThis.__copyTrace.op&&console.warn("[CLIPJOB] waiter-abort",Boolean(d?.aborted),performance.now());p(null)},g=rHe(i(a,l),c,m);'],
 ["sHe(g,h.instanceId)===void 0&&", 'g.action==="copy"&&console.warn("[CLIPJOB] before-hold"),sHe(g,h.instanceId)===void 0&&'],
 ["try{fe=await Wgr(p,h.instanceId,g,", 'try{g.action==="copy"&&(globalThis.__copyInvoked=true,globalThis.__copySteps=0,console.warn("[CLIPJOB] invoke",JSON.stringify(globalThis.__turnRecent??[])));fe=await Wgr(p,h.instanceId,g,'],
 ["const be=v4(fe.output);", 'const be=v4(fe.output);g.action==="copy"&&(globalThis.__copyTrace={op:String(be?.operation),instance:h.instanceId},console.warn("[CLIPJOB] admitted",be===void 0?"none":String(be.operation),be===void 0?"":String(be.generationValue),performance.now(),JSON.stringify(globalThis.__clipRecent??[])));'],
 ["const Re=await l(p,h.instanceId,be?.operation);", 'const Re=await l(p,h.instanceId,be?.operation);g.action==="copy"&&console.warn("[CLIPJOB] terminal",Re===null?"none":Re.fault?.fault?.code??"applied",performance.now());'],
];
export function patchPackedClipboardTraceV1(bytes:Buffer):string {
 assert.equal(createHash("sha256").update(bytes).digest("hex"),hash,"R12 trace artifact identity changed");let code=bytes.toString("utf8");
 for(const [needle,replacement] of hooks){assert.equal(code.split(needle).length,2,"R12 trace anchor changed");code=code.replace(needle,replacement)}
 return code;
}
export async function installPackedClipboardTraceV1(context:BrowserContext):Promise<void>{
 await context.route(`**/assets/${file}`,async route=>{
  const response=await route.fetch(), code=patchPackedClipboardTraceV1(await response.body());
  const headers={...response.headers()};delete headers["content-length"];delete headers.etag;await route.fulfill({response,headers,body:code});
 },{times:1});
}
