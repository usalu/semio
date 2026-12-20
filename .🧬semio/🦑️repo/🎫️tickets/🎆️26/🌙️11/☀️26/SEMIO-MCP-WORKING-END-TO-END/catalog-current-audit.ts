import {readFileSync,readdirSync} from "node:fs";
import {join,resolve} from "node:path";
import {createHash} from "node:crypto";
import {catalogGeneratorDigestV1,catalogOutputsDigestV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🧾️catalog-receipt/🟦️.ts";
import {registryCatalogInputView} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🟦️.ts";
import {TAXONOMY} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🟦️.ts";
const root=resolve("."),out=join(root,"✏️s/🧑‍💻dev/🧩️catalog/🤖️generated"),receipt=JSON.parse(readFileSync(join(out,"🧾️receipt.json"),"utf8")),view=registryCatalogInputView(root,TAXONOMY),digest=(value:string|Uint8Array)=>createHash("sha256").update(value).digest("hex");
const mismatch=[];for(const [op,path,expected] of receipt.inputs){let actual;try{actual=op==="dir"?digest(readdirSync(join(root,path),{withFileTypes:true}).map(e=>e.name+"\0"+(e.isDirectory()?"d":e.isSymbolicLink()?"l":e.isFile()?"f":"o")).sort().join("\n")):op==="kind"?String(view.kind(path)):digest(op==="text"?view.readText(path):view.readBytes(path));}catch{actual="unreadable";}if(actual!==expected)mismatch.push({op,path});}
console.log(JSON.stringify({generator:receipt.generator===catalogGeneratorDigestV1(root),outputs:receipt.outputs===catalogOutputsDigestV1(out),observations:receipt.inputs.length,mismatchCount:mismatch.length,examples:mismatch.slice(0,5)}));
