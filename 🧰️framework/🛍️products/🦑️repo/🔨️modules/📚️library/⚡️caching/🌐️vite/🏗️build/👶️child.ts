/** 🧰️ Runs the Vite artifact build and explicitly retires its build subprocesses. */
import {createRequire} from "node:module";
import {pathToFileURL} from "node:url";
import type {InlineConfig} from "vite";

const [packageFile,entry,root,configFile,configLoader,outDir,mode]=process.argv.slice(2);
if(!packageFile||!entry||!root||!configFile||!outDir||(mode!=="release"&&mode!=="prototype")
    ||(configLoader!=="bundle"&&configLoader!=="runner"&&configLoader!=="native"))throw Error("Complete Vite artifact build inputs required");
const require=createRequire(packageFile);
const esbuild=require("esbuild") as typeof import("esbuild");
const {createBuilder}=await import(pathToFileURL(entry).href) as typeof import("vite");
const options:InlineConfig={root,configFile,configLoader,mode,build:{outDir,emptyOutDir:true,minify:mode==="release"?"esbuild":false,...mode==="prototype"?{sourcemap:true}:{}}};
try{
 await (await createBuilder(options,null)).buildApp();
}finally{
 esbuild.stop();
}
