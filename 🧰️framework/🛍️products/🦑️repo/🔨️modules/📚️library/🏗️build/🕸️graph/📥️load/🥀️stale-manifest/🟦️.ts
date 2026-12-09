import {isAbsolute,relative,sep} from "node:path";
import type {BuildOwnerRegistryV1} from "../../🚪️admission/🟦️.ts";
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

const ABSENT=new Set(["ENOENT","ENOTDIR"]),QUOTED=/'((?:\/|[A-Za-z]:[\\/])[^']+)'/gu,GONE=/ENOENT|ENOTDIR|no such file/iu;

/** 🥀️ The paths a failure says are absent, in it and its causes: the `path` of an ENOENT or ENOTDIR error and the quoted absolute paths of a message that carries one across a worker boundary. */
function absentPathsV1(error:unknown):string[]{
  const found:string[]=[];
  for(let value=error,depth=0;value!==null&&typeof value==="object"&&depth<8;value=(value as {cause?:unknown}).cause,depth++){
    const {code,path,message}=value as {code?:unknown;path?:unknown;message?:unknown};
    if(typeof path==="string"&&ABSENT.has(String(code)))found.push(path);
    if(typeof message==="string"&&(ABSENT.has(String(code))||GONE.test(message)))for(const match of message.matchAll(QUOTED))found.push(match[1]!);
  }
  return found;
}

/** 🥀️ Turns an absent file that is the manifest (or a native root manifest) of a registered owner into the typed failure `BUILD_OWNER_MANIFEST_ABSENT`, naming the stale owner and the observed owner: the registry follow reconciles the stale row (dropped when git tracks nothing there) or refuses in English and German with the reconcile command, instead of the untyped, retried withheld-source failure. Any other failure answers `undefined`.
 * @see ../🧭️registry-follow/🟦️.ts
 * @see ./🧪️tests/🔣️.json */
export function staleOwnerManifestFailureV1(error:unknown,input:{readonly root:string;readonly registry:BuildOwnerRegistryV1;readonly owner:string}):Error|undefined{
  const manifests=new Map<string,string>();
  for(const owner of input.registry.owners){
    manifests.set(owner.manifest,owner.name);
    for(const native of owner.nativeRoots??[])manifests.set(native==="."?"Cargo.toml":native+"/Cargo.toml",owner.name);
  }
  for(const path of absentPathsV1(error)){
    const local=isAbsolute(path)?relative(input.root,path).split(sep).join("/"):path,stale=manifests.get(local);
    if(stale===undefined)continue;
    return Object.assign(refuseBuildV1("invalid","graph.build-owner-manifest-absent-required-by-stale",{local:String(local),owner:String(input.owner),stale:String(stale)},{cause:error}),{code:"BUILD_OWNER_MANIFEST_ABSENT"});
  }
  return undefined;
}
