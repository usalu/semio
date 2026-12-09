import {isAbsolute,relative,resolve} from "node:path";

/** 🔒️ The law of a snapshot-only build (a source root and no live source origin): its snapshot is the only checkout it observes or hands to the scheduler and preparation; `origin` is the checkout it must never read. */
export type SnapshotOnlyLawV1=Readonly<{snapshot:string;origin:string}>;
/** 🏷️ Which root the offending path was handed to. */
export type SnapshotOnlyRootKindV1="scheduler-cwd"|"scheduler-manifest"|"preparation-root"|"preparation-manifest"|"observation-anchor";

/** 🚫️ A root of a snapshot-only build lies outside its snapshot; names the kind, the offending path, the snapshot and the origin it must not reach. */
export class SnapshotOnlyRootErrorV1 extends Error{
 readonly code="snapshot-only-root";readonly kind:SnapshotOnlyRootKindV1;readonly path:string;readonly snapshot:string;readonly origin:string;
 constructor(kind:SnapshotOnlyRootKindV1,path:string,law:SnapshotOnlyLawV1){
  super(["Snapshot-only build refuses "+kind+" outside its snapshot: "+path+" (snapshot "+law.snapshot+", origin "+law.origin+")","Ein Snapshot-Bau verweigert "+kind+" außerhalb seines Snapshots: "+path+" (Snapshot "+law.snapshot+", Ursprung "+law.origin+")"].join("\n"));
  this.name="SnapshotOnlyRootErrorV1";this.kind=kind;this.path=path;this.snapshot=law.snapshot;this.origin=law.origin;
 }
}

/** 📜️ The law that binds a build, or `undefined` when it is not snapshot-only: no source root, a source root equal to the workspace, or a live source origin (a lane run keeps its host tools on the live workspace on purpose). */
export function snapshotOnlyLawV1(workspace:string,options:Readonly<{sourceRoot?:string;liveSourceOrigin?:unknown}>):SnapshotOnlyLawV1|undefined{
 if(options.sourceRoot===undefined||options.liveSourceOrigin!==undefined)return undefined;
 const snapshot=resolve(options.sourceRoot),origin=resolve(workspace);
 return snapshot===origin?undefined:Object.freeze({snapshot,origin});
}

/** 🧭️ Whether a path lies under the snapshot. */
export function underSnapshotV1(law:SnapshotOnlyLawV1,path:string):boolean{
 const distance=relative(law.snapshot,resolve(path));
 return distance===""||!isAbsolute(distance)&&distance!==".."&&!distance.startsWith(".."+"/")&&!distance.startsWith(".."+"\\");
}

/** ⚖️ Refuses the first root (in the given order) outside the snapshot of a snapshot-only build; a build without the law is not constrained. */
export function requireSnapshotOnlyRootsV1(law:SnapshotOnlyLawV1|undefined,roots:Readonly<Partial<Record<SnapshotOnlyRootKindV1,string|undefined>>>):void{
 if(!law)return;
 for(const [kind,path] of Object.entries(roots) as [SnapshotOnlyRootKindV1,string|undefined][])if(path!==undefined&&!underSnapshotV1(law,path))throw new SnapshotOnlyRootErrorV1(kind,path,law);
}
