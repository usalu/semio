import {createHash} from "node:crypto";
import {readFileSync,rmSync} from "node:fs";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import Ajv from "ajv";

const root=process.cwd(),owner=resolve(root,"🌎️hub/🧩️compositions/🗄️stdio"),output=resolve(import.meta.dir,"🗑️generated/stdio-catalog-check");
const module=await import(pathToFileURL(resolve(owner,"📇️publication/✅️trusted-stdio-catalog/🟦️.ts")).href);
const schema=JSON.parse(readFileSync(resolve(owner,"📇️publication/🧬️schema/🧬️trusted-stdio-catalog/🔣️.json"),"utf8"));
const receiptSchema=JSON.parse(readFileSync(resolve(owner,"📇️catalog/🧬️schema/🔣️.json"),"utf8"));
const ajv=new Ajv({strict:true,allErrors:true});ajv.addSchema(schema);ajv.addSchema(receiptSchema);
try{
 const publication=module.publishTrustedStdioCatalogV1({outDir:output}),bytes=readFileSync(publication.outPath),catalog=JSON.parse(bytes.toString("utf8"));
 const validate=ajv.getSchema(`${schema.$id}#/$defs/TrustedStdioCatalogV1`);
 if(!validate?.(catalog))throw Error(`Catalog schema: ${JSON.stringify(validate?.errors)}`);
 if(createHash("sha256").update(bytes).digest("hex")!==publication.catalogSha256)throw Error("Catalog digest differs");
 if(catalog.publication!=="committed"||!catalog.nativeCodecs.some((row:{artifactKind:string})=>row.artifactKind==="s.stdio.json"))throw Error("Committed JSON codec missing");
 console.log(`published catalog validated: ${bytes.length} bytes, ${catalog.nativeCodecs.length} native codecs, sha256 ${publication.catalogSha256}, component ${catalog.componentAdmission.status}`);
}finally{rmSync(output,{recursive:true,force:true});}
