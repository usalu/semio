import { build } from "vite";
import { resolve } from "node:path";
const outDir = resolve(import.meta.dirname,"🗑️generated/release");
const configFile = resolve("🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/🏗️builder/🌐️vite/🟦️.ts");
let n=0;
const progress = {
  name:"catalog-progress",
  transform(code,id){
    if (code.includes("STAFFAGE_DEFERRED:") && ++n%50===0) console.log(n,id.slice(-85));
  }
};
await build({configFile, mode:"release",plugins:[progress],build:{outDir,emptyOutDir:true,write:true}});
