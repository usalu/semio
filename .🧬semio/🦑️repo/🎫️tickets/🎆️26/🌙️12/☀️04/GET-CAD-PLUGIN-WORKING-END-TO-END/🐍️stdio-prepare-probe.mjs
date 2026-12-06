import {resolve} from "node:path";
const root=process.cwd(),hub=resolve(root,"🌎️hub");
const mod=await import(resolve(hub,"🧩️compositions/🗄️stdio/🧩️composition/🟦️.ts"));
try{console.log(JSON.stringify(mod.prepareStdioComposition(root,resolve(hub,"🧩️compositions/🗄️stdio"),"stdio-cad")));}catch(error){console.log("PROBE-ERROR",error?.stack??String(error));}
