import {test,expect} from "bun:test";
import {readFileSync,existsSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
const base=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"),build=resolve(base,"🏗️build");
test("sealed recovery source sites are captured",async()=>{
 const scanner=await import(pathToFileURL(resolve(base,"⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧭️sites/🟦️.ts")).href);
 const checks=[
  ["📸️snapshot/🚪️door/🟦️.ts","../../🚀️bootstrap/⌨️cli/🎯️selector/🟦️.ts","static"],
  ["📸️snapshot/🚪️door/🟦️.ts","../../🚀️bootstrap/⌨️cli/🟦️.ts","dynamic"],
  ["📸️snapshot/🚪️door/🟦️.ts","../../🌡️host-capacity/🧹️disk-recovery/🧬️schema/🔣️.json","dynamic"],
  ["🚀️bootstrap/⌨️cli/🎯️selector/🟦️.ts","../🧬️schema/🔣️.json","static"],
  ["🚀️bootstrap/⌨️cli/🟦️.ts","./🎯️selector/🟦️.ts","static"],
  ["🚀️bootstrap/⌨️cli/🔌️ports/🟦️.ts","../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/📜️script.ts","dynamic"]
 ];
 for(const [file,specifier,kind] of checks){const owner=resolve(build,file!),sites=scanner.closureLiteralSitesV1(owner,readFileSync(owner,"utf8"));expect(sites.some((site:{specifier:string;kind:string})=>site.specifier===specifier&&site.kind===kind),file).toBe(true);expect(existsSync(resolve(dirname(owner),specifier!)),specifier).toBe(true);}
});
