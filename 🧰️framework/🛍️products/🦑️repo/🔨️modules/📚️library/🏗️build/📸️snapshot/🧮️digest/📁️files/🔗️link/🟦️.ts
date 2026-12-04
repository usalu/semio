import {isAbsolute,relative,sep} from "node:path";

/** 🔗️ Names an absolute target inside the live checkout relative to its root. */
export function snapshotInsideTargetV1(root:string,target:string):string|undefined{
 if(!isAbsolute(target))return;
 const path=relative(root,target);
 return path===".."||path.startsWith(".."+sep)||isAbsolute(path)?undefined:path;
}

/** 🧬️ Records link identity in the same form before and after snapshot materialization. */
export function snapshotLinkFingerprintV1(root:string,target:string):string{
 const inside=snapshotInsideTargetV1(root,target);
 return "link:"+(inside===undefined?target:"@root/"+inside.split(sep).join("/"));
}
