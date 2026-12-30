import {test,expect} from "bun:test";
import {resolve,join} from "node:path";
import {readFileSync} from "node:fs";
import {parseLog,cli} from "./browser-site-observer.mjs";
const root=resolve(import.meta.dir,"../../../../../../..");
const {reportStaticSiteV1}=await import(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️site/📦️publication/🟦️.ts"));
const {withProgressSinkV1,createCliSinkV1}=await import(join(root,"🧰️framework/🔨️modules/🏃️process/🏗️build/🗣️language/📣️progress/🟦️.ts"));
test("real publication reporter renders one observer-compatible line",()=>{const lines:string[]=[],site=resolve("published-site"),sink=createCliSinkV1({environment:{SEMIO_LANGUAGE:"en"},write:(line:string)=>{lines.push(line)}});withProgressSinkV1(sink,()=>reportStaticSiteV1({version:1,site:"1234567890abcdef",bytes:5,files:[{path:"index.html",bytes:5,sha256:"a".repeat(64)}]} as never,site));lines.push("Local site trinity-jack: "+site);const found=parseLog(lines.join("\n"));expect(found.publications).toEqual([{site:"1234567890abcdef",files:1,bytes:5,out:site}]);const digest="a".repeat(64);expect(cli(site,4096,digest).inner).toEqual(["repo","dev","browser-site","trinity-jack","release","--component-source="+digest,"--site-output="+site]);});

test("native local-site title matches its owner and is not publication evidence",()=>{const owner=readFileSync(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️site/📜️script.ts"),"utf8");expect(owner).toContain("Local site ${args[0]}: ${destination}");expect(parseLog("Local site trinity-jack: /work/site").publications).toEqual([])});
