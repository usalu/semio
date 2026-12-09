import {join} from "node:path";
import {pathToFileURL} from "node:url";
const engine=await import(pathToFileURL(join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🟨️.mjs")));
try{console.log("closure files",engine.nxBuildEngineClosureV1().files.length);}catch(error){console.log("refused",error.message);}
