import {createPatch} from "diff";
const base=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️24/GET-DWG-ARTIFACT-EDITOR-PRODUCTION-READY/";
const changes=[
 ["verify-dwg-origin.mjs",`    child.once("error", reject);
    child.once("exit", (code, signal) => code === 0 ? resolve() : reject(new Error("repo ended with " + (signal ?? code))));`,`    let failure;
    child.once("error", error => { failure = error; });
    child.once("close", (code, signal) => failure !== undefined ? reject(failure) : code === 0 ? resolve() : reject(new Error("repo ended with " + (signal ?? code))));`],
 ["stage-verified-dwg.ts",`        test.once("error",reject);
        test.once("close",(code,signal)=>code===0?complete():reject(new Error("Packed DWG verification ended with "+(signal??code))));`,`        let failure: Error | undefined;
        test.once("error",error=>{failure=error;});
        test.once("close",(code,signal)=>failure!==undefined?reject(failure):code===0?complete():reject(new Error("Packed DWG verification ended with "+(signal??code))));`],
 ["build-and-stage-dwg.mjs",`  child.once("error",reject);
  child.once("close",(code,signal)=>code===0?complete():reject(new Error("repo ended with "+(signal??code))));`,`  let failure;
  child.once("error",error=>{failure=error;});
  child.once("close",(code,signal)=>failure!==undefined?reject(failure):code===0?complete():reject(new Error("repo ended with "+(signal??code))));`],
];
let output="";
for(const [file,before,after] of changes){const path=base+file,source=await Bun.file(path).text(),index=source.indexOf(before);if(index<0||source.indexOf(before,index+before.length)>=0)throw Error("Expected unique live anchor: "+path);const next=source.slice(0,index)+after+source.slice(index+before.length);output+=createPatch(path,source,next,"live","held");}
await Bun.write(base+"dwg-verifier-cancel-held.patch",output);
console.log("held patch generated; no live source changed");
