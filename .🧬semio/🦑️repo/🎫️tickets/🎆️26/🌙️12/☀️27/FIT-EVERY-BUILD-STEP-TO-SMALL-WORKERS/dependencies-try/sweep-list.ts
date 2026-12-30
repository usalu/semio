import {existsSync,readdirSync,statSync} from "node:fs";
import {join} from "node:path";
const processes="/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🧪️testing/🏖️sandbox";
const {sandboxParentsV1}=await import(processes+"/📐️layout/🟦️.ts"),{sandboxRootAliveV1,readSandboxOwnerV1,classifyAttachedImagesV1}=await import(processes+"/🧹️image-sweep/🟦️.ts"),{attachedDiskImagesV1}=await import(processes+"/🖼️images/🟦️.ts"),protocol=(await import(processes+"/🧹️image-sweep/🧬️schema/🔣️.json")).default.definitions.Protocol.const;
const parents=sandboxParentsV1({extra:[]}),name=new RegExp(protocol.sandboxName,"u");let dead=0,unclear=0;
for(const parent of parents.roots){if(!existsSync(parent))continue;for(const entry of readdirSync(parent).filter(entry=>name.test(entry))){const root=join(parent,entry);if(sandboxRootAliveV1(root))continue;const owner=readSandboxOwnerV1(root);owner===undefined?unclear++:dead++;console.log((owner===undefined?"NO OWNER ROW":"owner "+owner.pid+" gone")+"  age "+Math.round((Date.now()-statSync(root).mtimeMs)/60000)+" min  "+root);}}
for(const row of classifyAttachedImagesV1(attachedDiskImagesV1()))if(row.kind==="leaked")console.log("leaked image "+row.image);
console.log("would remove: "+dead+" with a dead owner, "+unclear+" without an owner row");
console.log("session parents (stranded images only): "+parents.sessions.join(", "));
