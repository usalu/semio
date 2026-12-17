import {readFile} from "node:fs/promises";
import {isAbsolute,relative,resolve,sep} from "node:path";
import {isDeepStrictEqual} from "node:util";
import {selectPdfModule} from "./activation-module.ts";
import {managedPdfProofMatchesV1,verifyManagedPdfProductV1,type ManagedPdfProductV1} from "./acceptance-cut.ts";

type Ports={read:(path:string)=>Promise<Uint8Array>;verify:(products:string,module:string,source:string,repository:string)=>Promise<ManagedPdfProductV1>};
const canonical=(path:string)=>isAbsolute(path)&&resolve(path)===path;

/** 🧾️ Binds a connected activation to its verified physical cut and stable grouped product. */
export async function prepareConnectedPdfSelectionV1(products:string,environment:Readonly<Record<string,string|undefined>>,directory:string,repository:string,ports:Ports={read:readFile,verify:verifyManagedPdfProductV1}):Promise<Readonly<{module:string;cut?:string;recheck:()=>Promise<void>}>>{
 const requested=environment.PDF_CONNECTED_COMPONENT_MODULE,source=environment.PDF_CONNECTED_SOURCE_ROOT,proofPath=environment.PDF_CONNECTED_COMPONENT_PROOF;
 if(requested===undefined&&source===undefined)return {module:selectPdfModule(products,undefined,false,directory),recheck:async()=>{}};
 if(!requested||!source||!proofPath||!canonical(source)||!canonical(proofPath))throw Error("Connected cut module requires exact source root and proof");
 const module=selectPdfModule(products,requested,true,directory),cut=relative(resolve(products),module).split(sep)[1]!;
 const original=Buffer.from(await ports.read(proofPath)),proof=JSON.parse(original.toString("utf8"));
 const verify=async()=>{const product=await ports.verify(products,module,source,repository);if(product.module!==module||product.cut!==cut||!product.group||proof.cut!==cut||!managedPdfProofMatchesV1(proof,product))throw Error("Connected PDF cut proof differs from its managed product");return product;};
 const initial=structuredClone(await verify());
 return {module,cut,recheck:async()=>{if(!Buffer.from(await ports.read(proofPath)).equals(original)||!isDeepStrictEqual(await verify(),initial))throw Error("Connected PDF cut identity changed during activation");}};
}
