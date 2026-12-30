import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
const require=createRequire(import.meta.url), Ajv=require("ajv"), diff=require("diff");
const schema=JSON.parse(await readFile(new URL("./flat-land-ingress.schema.json",import.meta.url)));
const validate=new Ajv({strict:false,allErrors:true}).compile(schema), hash=b=>createHash("sha256").update(b).digest("hex"), utf8=new TextDecoder("utf-8",{fatal:true});
/** 🧾️ Checks a bounded in-memory flat input; the caller owns physical path proof and never mutates the live tree. */
export function checkFlatIngress(descriptorBytes,expectedDescriptorHash,payloads,current,physical) {
 if(descriptorBytes.byteLength>16*1024*1024||hash(descriptorBytes)!==expectedDescriptorHash)throw Error("descriptor digest");
 const descriptor=JSON.parse(utf8.decode(descriptorBytes));if(!validate(descriptor))throw Error("descriptor schema");
 const paths=new Set(),names=new Set(),identities=new Set(),result=new Map();let total=descriptorBytes.byteLength,outputTotal=0;
 for(const row of descriptor.entries){
  const parts=row.path.split("/");if(row.path.length>256||parts[0]!=="🧰️framework"||parts.length<2||/[\\:\u0000-\u001f\u007f]/u.test(row.path)||parts.some(p=>!p||p==='.'||p==='..'||['.git','node_modules','.cache','target'].includes(p))||['flat-stage.json','stage.json','patch-stage.json'].includes(row.payload)||paths.has(row.path)||names.has(row.payload))throw Error("path or duplicate");
  paths.add(row.path);names.add(row.payload);const evidence=physical(row.path,row.kind);
  if(!evidence?.safe||(row.kind==='patch'&&(!evidence.identity||identities.has(evidence.identity)))||(row.kind==='create'&&!evidence.absent))throw Error("physical custody");
  if(evidence.identity)identities.add(evidence.identity);
  const source=current.get(row.path),payload=payloads.get(row.payload);if(!(payload instanceof Uint8Array)||hash(payload)!==row.payloadSha256)throw Error("payload digest");
  total+=payload.byteLength+(source?.byteLength??0);if(total>16*1024*1024)throw Error("input limit");
  if(row.kind==='patch'&&(!(source instanceof Uint8Array)||hash(source)!==row.pre))throw Error("source drift");
  if(row.kind==='create'&&source!==undefined)throw Error("new target exists");
  const output=row.kind==='create'?payload:diff.applyPatch(utf8.decode(source),utf8.decode(payload),{fuzzFactor:0});
  if(output===false)throw Error("patch mismatch");const bytes=typeof output==='string'?new TextEncoder().encode(output):output;
  outputTotal+=bytes.byteLength;if(outputTotal>16*1024*1024)throw Error("output limit");if(hash(bytes)!==row.post)throw Error("postimage digest");result.set(row.path,bytes);
 }
 return {descriptor,result};
}
