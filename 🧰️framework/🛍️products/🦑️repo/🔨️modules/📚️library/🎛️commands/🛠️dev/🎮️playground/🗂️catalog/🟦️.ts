import {posix} from "node:path";
import {parseCatalogPublicationV1} from "../../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/📣️publication/🟦️.ts";

type Provider=Readonly<{ownerRoot:string;sourcePath:string}>;
type Ports=Readonly<{kind:(path:string)=>string|null;readText:(path:string)=>string}>;
const relativePath=(value:string)=>!!value&&value.length<=256&&value===value.normalize("NFC")&&!/^[\\/]|^[a-z]:|[\\\u0000-\u001f]/iu.test(value)&&value.split("/").every(part=>!!part&&part!=="."&&part!=="..");

/** 🗂️ Selects one retained catalog from its registered owner's closed publication data. */
export function retainedCatalogRootFromDataV1(providers:readonly Provider[],ports:Ports):string{
 if(!Array.isArray(providers)||providers.length>64)throw Error("Bounded catalog providers required");
 const roots:string[]=[];
 for(const provider of providers){
  const {ownerRoot,sourcePath}=provider;
  if(!relativePath(ownerRoot)||!relativePath(sourcePath)||!sourcePath.startsWith(ownerRoot+"/"))throw Error("Catalog source must belong to its registered owner");
  const owner=ports.kind(ownerRoot);if(owner===null)continue;
  if(owner!=="directory"||ports.kind(sourcePath)!=="file"||posix.basename(sourcePath)!=="🟦️.ts")throw Error("Regular registered catalog source required");
  const specification=posix.join(posix.dirname(sourcePath),"🔣️.json");
  if(ports.kind(specification)!=="file")throw Error("Regular catalog publication specification required");
  const authored=parseCatalogPublicationV1(JSON.parse(ports.readText(specification)));
  if(!authored.ownerRoot.startsWith(ownerRoot+"/")&&authored.ownerRoot!==ownerRoot||!sourcePath.startsWith(authored.ownerRoot+"/"))throw Error("Catalog publication must belong to its registered source owner");
  const receipt=posix.join(authored.outputRoot,"📣️publication.json");
  if(ports.kind(receipt)!=="file")throw Error("Regular retained catalog publication required");
  const generated=parseCatalogPublicationV1(JSON.parse(ports.readText(receipt)));
  if(generated.ownerRoot!==authored.ownerRoot||generated.outputRoot!==authored.outputRoot)throw Error("Retained catalog publication differs from its authored root");
  roots.push(authored.outputRoot);
 }
 if(roots.length!==1)throw Error("Exactly one retained catalog publication required");
 return roots[0]!;
}
