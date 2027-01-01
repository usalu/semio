/** 🧵 Boots the exact virtual R368 edition worker in an isolated Bun thread. */
import {plugin} from "bun";
import {dirname,resolve} from "node:path";
import {updates} from "./ifc-standalone-r368-portable";
plugin({name:"r368-exact-worker",setup(build){
 build.onResolve({filter:/[.](?:ts|json)$/u},({path,resolveDir,importer})=>{const target=resolve(resolveDir??dirname(importer),path);if(updates.has(target))return {path:target}});
 for(const [path,contents] of updates)build.onLoad({filter:new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$")},()=>({contents,loader:path.endsWith(".json")?"json":"ts",resolveDir:dirname(path)}));
}});
await import(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition-worker.ts"));

postMessage({kind:"test-thread-ready"});
