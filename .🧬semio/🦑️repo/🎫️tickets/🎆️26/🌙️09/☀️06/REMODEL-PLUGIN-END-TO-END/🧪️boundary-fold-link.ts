import {resolve} from "node:path";
import {pathToFileURL} from "node:url";

const base="🧰️framework/🛍️products/🦑️repo/🔨️modules";
const checks=[
 [`${base}/🤝️shared-worktree/🚧️boundary/🟦️.ts`,"foldNameV1"],
 [`${base}/📚️library/🎛️commands/🛠️dev/🟦️.ts`,"DevScript"],
 [`${base}/📚️library/🎛️commands/🛠️dev/🌐️browser-site/🟦️.ts`,"runNativeBrowserSiteV1"],
] as const;
for(const [path,name] of checks){
 const module=await import(pathToFileURL(resolve(path)).href);
 if(typeof module[name]!=="function")throw Error(`${path}: ${name} is not a function`);
 if(name==="foldNameV1"&&(module[name]("Straße")!=="strasse"||module[name]("Σ")!==module[name]("ς")))throw Error("fold vectors failed");
 console.log(`${path}: ${name} linked`);
}
