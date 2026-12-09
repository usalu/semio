import {readFileSync} from "node:fs";
import {resolve,sep} from "node:path";

/** 🪞️ Whether `path` is the checkout of the caller whose repository root is `root` and whose original checkout (the one a command snapshot copies) is `original`: the identity of the path, not containment. A path below a root, a parent and every other checkout are refused. The decision which physical root to read from (snapshot) or store in (original) stays with the call site. */
export function sameCheckoutRootsV1(authority,path){
 const candidate=resolve(path);return candidate===resolve(authority.root)||candidate===resolve(authority.original);
}

/** 🪞️ The same law for an already validated caller record that names `workspaceRoot` and, inside a command snapshot, `originalRoot`. */
export function sameWorkspaceCheckoutV1(caller,path){
 return sameCheckoutRootsV1({root:caller.workspaceRoot,original:caller.originalRoot??caller.workspaceRoot},path);
}

/** 🧊️ The original checkout a command snapshot copies, or `undefined`: the environment of the issuing process binds the receipt of the snapshot (digest of the content, original root, snapshot root); `candidate` is vouched for when that receipt carries exactly the digest of the environment and `candidate` is the snapshot root or below it. Only the process that issues caller capabilities reads it; every later check takes the result from the capabilities. The receipt is not hashed against the files again (that would read the whole closure). */
export function frozenOriginOfV1(candidate,environment){
 const file=environment.SEMIO_SOURCE_SNAPSHOT_RECEIPT,marker=environment.SEMIO_SOURCE_SNAPSHOT;
 if(file===undefined||marker===undefined)return undefined;
 try{
  const receipt=JSON.parse(readFileSync(file,"utf8"));
  if(receipt.digest!==marker||typeof receipt.liveRoot!=="string"||typeof receipt.snapshotRoot!=="string")return undefined;
  const frozen=resolve(receipt.snapshotRoot),inside=resolve(candidate);
  return inside===frozen||inside.startsWith(frozen+sep)?resolve(receipt.liveRoot):undefined;
 }catch{return undefined;}
}

/** 🏠️ The checkout whose machine state and caches (Cargo target and build directories, leases, stores) a caller uses: the original live checkout inside a command snapshot, else its own workspace. The sources are the snapshot's by value, the machine state is never the snapshot's. */
export function machineRootOfV1(caller){
 return resolve(caller.originalRoot??caller.workspaceRoot);
}

/** 🪪️ The plain workspace caller of a process born in `root`: inside a command snapshot it names the original checkout the verified receipt of `environment` copies, so every same-checkout check can honour it. */
export function workspaceCallerV1(root,environment){
 const original=frozenOriginOfV1(root,environment);return original===undefined||original===resolve(root)?{workspaceRoot:root}:{workspaceRoot:root,originalRoot:original};
}
