import {writeFileSync} from "node:fs";
import {join} from "node:path";
import {storeHalfV1,readHalfBodyV1} from "../../🟨️.mjs";
export async function runCapturedBuildSourceV1(args:string[]){
 const root=args[0]!,hash=storeHalfV1({root,format:"f",registryDigest:"r",owner:"o",half:"inputs",question:"q",facts:{answer:42},rows:[]});
 writeFileSync(join(root,"result.json"),JSON.stringify({hash,body:readHalfBodyV1(root,"o","q")}));
}
