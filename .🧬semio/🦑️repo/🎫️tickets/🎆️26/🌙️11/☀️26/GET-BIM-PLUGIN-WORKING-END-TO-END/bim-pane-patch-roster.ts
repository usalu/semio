import type { MountReceiver, MountTransition } from "../../../../../../../🔨️modules/🛰️backbone/🧱️worker-wire/🪟️mount/🟦️.ts";

type Roster = Readonly<{ windows: readonly Readonly<{id:string;windowKindId:string}>[] }>;
/** 🪟 Captures receiver-owned mounts against one verified current roster. */
export function snapshotPanePatchMounts(receiver:MountReceiver,roster:Roster,observed:ReadonlyMap<string,string>,windowKinds:ReadonlySet<string>,surfaceKeys:ReadonlySet<string>):readonly MountTransition[] {
 if(!Array.isArray(roster.windows)||roster.windows.length>64||observed.size!==roster.windows.length)throw Error("pane-patch-roster-unavailable");
 const windows=new Map<string,string>();
 for(const row of roster.windows){if(!row||typeof row.id!=="string"||typeof row.windowKindId!=="string"||windows.has(row.id)||observed.get(row.id)!==row.windowKindId||!windowKinds.has(row.windowKindId)||surfaceKeys.has(row.id))throw Error("pane-patch-roster-mismatch");windows.set(row.id,row.windowKindId)}
 const mounts=receiver.snapshotCurrent();
 if(mounts.length>64)throw Error("pane-patch-roster-capacity");
 for(const mount of mounts)if(windows.get(mount.windowId)!==mount.kind)throw Error("pane-patch-mount-roster-mismatch");
 return mounts;
}
