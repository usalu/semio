import type { MountTransition } from "../../../../../../../🔨️modules/🛰️backbone/🧱️worker-wire/🪟️mount/🟦️.ts";

type Window = Readonly<{ id:string; windowKindId:string }>;
export type PanePatchTurnScope = Readonly<{ mounts:()=>readonly MountTransition[]; nonPane:(surface:string)=>boolean; assertMountCurrent:(mount:MountTransition)=>void; assertCurrent:()=>void }>;
const key=(m:MountTransition)=>JSON.stringify([m.session,m.sequence,m.type,m.windowId,m.kind,m.incarnation]);
const windows=(rows:readonly Window[])=>{if(rows.length>64)throw Error("pane-repaint-roster-capacity");const map=new Map<string,string>();for(const row of rows){if(!row.id||!row.windowKindId||map.has(row.id))throw Error("pane-repaint-roster-invalid");map.set(row.id,row.windowKindId)}return map};
/** 🪟 Pins the pre-turn mount set and both verified host rosters through one repaint. */
export function capturePanePatchRepaint(prior:readonly Window[] | null,next:readonly Window[],surfaceKeys:ReadonlySet<string>,snapshot:()=>readonly MountTransition[],verify:()=>void):PanePatchTurnScope {
 verify();const before=prior===null?null:windows(prior),after=windows(next),keys=new Set(surfaceKeys);for(const [id,kind] of after)if(keys.has(id)&&id!==kind)throw Error("pane-repaint-surface-collision");
 const mounts=Object.freeze(snapshot().map(m=>Object.freeze({...m})));if(mounts.length>64)throw Error("pane-repaint-mount-capacity");
 const ids=new Set<string>();for(const m of mounts){if(m.type!=="mount"||ids.has(m.windowId)||!before||before.get(m.windowId)!==m.kind||after.get(m.windowId)!==m.kind)throw Error("pane-repaint-mount-mismatch");ids.add(m.windowId)}
 const expected=mounts.map(key).sort();
 const current=()=>{verify();const actual=snapshot().map(key).sort();if(actual.length!==expected.length||actual.some((v,i)=>v!==expected[i]))throw Error("pane-repaint-mount-changed");verify()};
 current();
 return Object.freeze({mounts:()=>{current();return mounts},nonPane:(surface:string)=>{current();return (keys.has(surface)||after.has(surface))&&!ids.has(surface)},assertMountCurrent:(mount:MountTransition)=>{current();if(!expected.includes(key(mount)))throw Error("pane-repaint-mount-retired")},assertCurrent:current});
}
