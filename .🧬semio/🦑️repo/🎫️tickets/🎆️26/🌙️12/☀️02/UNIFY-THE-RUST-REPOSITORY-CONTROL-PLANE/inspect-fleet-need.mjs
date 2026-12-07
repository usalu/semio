/** 🔎️ Read the current signed fleet need fields without submitting work. */
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd(),p=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚢️status/🟦️.ts");
const {readRemoteExecutionFleetLoadV1}=await import(pathToFileURL(p).href);
const report=await readRemoteExecutionFleetLoadV1({root,environment:process.env,timeoutMilliseconds:5000,signal:AbortSignal.timeout(7000)});
console.log(JSON.stringify(report?.table?.machines?.map(x=>({origin:x.origin,ageSeconds:x.ageSeconds,freeMegabytes:x.freeMegabytes,availableMegabytes:x.availableMegabytes??null}))));
