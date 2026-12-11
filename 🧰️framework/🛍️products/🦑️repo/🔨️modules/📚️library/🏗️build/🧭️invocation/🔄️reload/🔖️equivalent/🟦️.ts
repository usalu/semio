import {createHash} from "node:crypto";
import {relative,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {readSealedReceiptV1,sealedEntryOfV1,type SealedEntryV1} from "../../../🏛️sealed/🟦️.ts";
import {hostServiceRevisionPathsV1} from "../../🛰️plan/🟦️.ts";

const library=fileURLToPath(new URL("../../../",import.meta.url));

/** 🔖️ The digest of the service code inside one sealed snapshot: the content digests the receipt of the snapshot recorded for the files of `hostServiceRevisionPathsV1` (a path the snapshot does not hold counts as absent), `undefined` when the receipt is gone or holds no tree. This revision describes the host code only; captured workers require the exact seal of their parent.
 * @see ../../../🏛️sealed/🟦️.ts the receipt, ../../🛰️plan/🟦️.ts `hostServiceRevisionV1` the live twin */
export function sealedServiceRevisionV1(root:string,store:SealedEntryV1,digest:string,paths:readonly string[]=hostServiceRevisionPathsV1().map(path=>relative(root,resolve(library,path)).split("\\").join("/"))):string|undefined{
 const tree=readSealedReceiptV1(store,digest)?.tree;
 if(!tree)return undefined;
 const known=new Map(tree.files.map(([path,sha256])=>[path,sha256]));
 const hash=createHash("sha256");
 for(const path of paths)hash.update(path+"\0"+(known.get(path)??"absent")+"\0");
 return hash.digest("hex");
}

/** 🟰️ Whether the same sealed snapshot retains an intact service receipt: captured workers inherit the parent seal, so different seals are never interchangeable. A missing receipt is never equivalent, so the answer errs towards starting a service.
 * @see ./🧪️tests */
export async function sealedServicesEquivalentV1(root:string,entry:string|undefined,left:string,right:string):Promise<boolean>{
 if(left!==right)return false;
 try{
  const key=entry??await(await import("../🟦️.ts")).hostSealedEntryKeyV1(),store=sealedEntryOfV1(root,key),first=sealedServiceRevisionV1(root,store,left);
  return first!==undefined&&first===sealedServiceRevisionV1(root,store,right);
 }catch{return false;}
}
