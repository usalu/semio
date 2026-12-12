import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {createHash} from "node:crypto";
import {inflateRawSync} from "node:zlib";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc"),dir=root+"/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧬️schema/📚️catalog",{ifc4Catalog}=await import(dir+"/🟦️.ts"),{encodeCatalogPack}=await import(root+"/📚️catalog/🛠️extract/📦️pack.ts"),{validation:_,...retained}=ifc4Catalog,old=readFileSync(dir+"/catalog.ifcpack"),fresh=encodeCatalogPack(retained),digest=(v:Uint8Array)=>createHash("sha256").update(v).digest("hex"),oldRaw=inflateRawSync(old),freshRaw=inflateRawSync(fresh);
console.log(JSON.stringify({oldBytes:old.length,newBytes:fresh.length,oldSha256:digest(old),newSha256:digest(fresh),oldInflatedBytes:oldRaw.length,newInflatedBytes:freshRaw.length,oldInflatedSha256:digest(oldRaw),newInflatedSha256:digest(freshRaw),sameInflated:Buffer.from(oldRaw).equals(Buffer.from(freshRaw))}));
