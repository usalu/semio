import type { MountTransition } from "../../../../../../../🔨️modules/🛰️backbone/🧱️worker-wire/🪟️mount/🟦️.ts";
import type { PanePatchTurnScope } from "./pane-patch-repaint.ts";
type Window=Readonly<{id:string;windowKindId:string}>;
const same=(a:MountTransition,b:MountTransition)=>a.session===b.session&&a.sequence===b.sequence&&a.type===b.type&&a.windowId===b.windowId&&a.kind===b.kind&&a.incarnation===b.incarnation;
const key=(m:MountTransition)=>JSON.stringify([m.session,m.sequence,m.type,m.windowId,m.kind,m.incarnation]);
const index=(rows:readonly Window[])=>{if(rows.length>64)throw Error("pane-close-roster-capacity");const result=new Map<string,string>();for(const row of rows){if(!row.id||!row.windowKindId||result.has(row.id))throw Error("pane-close-roster-invalid");result.set(row.id,row.windowKindId)}return result};
/** 🪟 Pins the authenticated revoked mount and every other current mount for one close-control turn. */
export function capturePaneCloseControlScope(mount:MountTransition,close:MountTransition,prior:readonly Window[],next:readonly Window[],surfaceKeys:ReadonlySet<string>,snapshot:()=>readonly MountTransition[],verify:()=>void):PanePatchTurnScope {
 if(!mount||!close||mount.type!=="mount"||close.type!=="close"||!Number.isSafeInteger(mount.sequence)||!Number.isSafeInteger(close.sequence)||mount.sequence<1||close.sequence!==mount.sequence+1||mount.session!==close.session||mount.windowId!==close.windowId||mount.kind!==close.kind||mount.incarnation!==close.incarnation)throw Error("pane-close-roster-owner");
 verify();const before=index(prior),after=index(next),keys=new Set(surfaceKeys),closed=Object.freeze({...mount});
 if(before.get(closed.windowId)!==closed.kind||(after.has(closed.windowId)&&after.get(closed.windowId)!==closed.kind))throw Error("pane-close-roster-mismatch");
 for(const [id,kind] of after)if(keys.has(id)&&id!==kind)throw Error("pane-close-roster-collision");
 const mounts=Object.freeze(snapshot().map(m=>Object.freeze({...m})));if(mounts.length>64)throw Error("pane-close-roster-capacity");
 const ids=new Set<string>();for(const m of mounts){if(m.type!=="mount"||m.windowId===closed.windowId||ids.has(m.windowId)||before.get(m.windowId)!==m.kind||after.get(m.windowId)!==m.kind)throw Error("pane-close-roster-mismatch");ids.add(m.windowId)}
 const expected=mounts.map(key).sort();
 const current=()=>{verify();const actual=snapshot().map(key).sort();if(actual.length!==expected.length||actual.some((v,i)=>v!==expected[i]))throw Error("pane-close-roster-changed");verify()};
 current();
 return Object.freeze({mounts:()=>{current();return mounts},nonPane:(surface:string)=>{current();return surface!==closed.windowId&&!ids.has(surface)&&(keys.has(surface)||after.has(surface))},assertMountCurrent:(m:MountTransition)=>{current();if(!same(m,closed)&&!expected.includes(key(m)))throw Error("pane-close-roster-mount-retired")},assertCurrent:current});
}
