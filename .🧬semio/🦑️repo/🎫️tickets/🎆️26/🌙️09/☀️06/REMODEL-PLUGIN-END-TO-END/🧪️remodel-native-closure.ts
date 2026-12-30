import {wire,nativeDependencyRoots} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🦀️native-manifests/🟨️.mjs";
import {fileURLToPath} from "node:url";
const root=fileURLToPath(new URL("../../../../../../../",import.meta.url));
wire({sourceAnalyses:{},coordinates:{buildPath:p=>p.replaceAll('\\','/'),SCRIPT_BASENAME:'📜️script.ts'},targetPolicy:{}});
try {const paths=nativeDependencyRoots("🌎️hub/🧩️compositions/📸️remodel/🧩️component/📦️packages/🦀️rust",root,false); console.log(JSON.stringify({ok:true,count:paths.length,containsPuzzle:paths.some(x=>x.includes('🌀️procedural')),containsNodeGraph:paths.some(x=>x.includes('node-graph'))}));} catch(e) {console.log(JSON.stringify({error:e.message,code:e.code,manifest:e.manifest,dependant:e.dependant}));}
