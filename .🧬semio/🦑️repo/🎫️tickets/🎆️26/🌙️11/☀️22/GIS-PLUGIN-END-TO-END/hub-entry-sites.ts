import {readFile} from "node:fs/promises";
import {join} from "node:path";
const root=process.cwd(),module=await import(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧭️sites/🟦️.ts"));
for(const file of ["🌎️hub/🚀️local-bootstrap/👷️dev-owner/📸️child/🟦️.ts","🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve/⌨️command/🟦️.ts"]){const source=await readFile(join(root,file),"utf8"),sites=module.closureEntrySitesV1(file,source);if(sites.some(site=>site.specifier===null)||!sites.length)throw Error(JSON.stringify(sites));process.stdout.write(JSON.stringify({file,sites})+"\n");}
