/** 🔏️ Builds only the capture `repo run` makes of the build graph's code (no plan, no graph read) and says whether it holds a test runner or an installed package: exit 0 clean, 1 refused or reached, with the import chain. usage, from the root of a checkout or of a whole copy with the stage laid over it: bun capture-reaches-no-test-runner.ts [<entry, from the root>...] */
import {existsSync} from "node:fs";
const root=process.cwd(),library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/",tools=root+"/"+library+"⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧪️tests/🧭️closure-law/🟦️.ts";
const text=await Bun.file(tools).text(),from=/import\s*\{([^}]*\bcaptureNxAuthorizerSourcesV1\b[^}]*)\}\s*from\s*"([^"]+)"/u.exec(text);if(!from)throw Error("the closure law imports its capture otherwise now");
const {captureNxAuthorizerSourcesV1,nxAuthorizerCapturedBytesV1}=await import(new URL(from[2]!,"file://"+tools).pathname.split("/").map(decodeURIComponent).join("/")) as any;
const entries=process.argv.slice(2);if(entries.length===0)entries.push(library+"🏗️build/🕸️graph/🟦️.ts");let bad=0;
for(const entry of entries){
 if(!existsSync(root+"/"+entry))throw Error("no such entry: "+entry);
 const started=performance.now(),seconds=()=>((performance.now()-started)/1000).toFixed(1)+" s";
 try{
  const paths=[...nxAuthorizerCapturedBytesV1(await captureNxAuthorizerSourcesV1(root,entry,AbortSignal.timeout(300000))).keys()] as string[],hit=paths.filter(path=>path.endsWith("/🔬️test-file/🧪️vitest/🟦️.ts")||path.split("/").includes("node_modules"));
  console.log(hit.length?"REACHED":"clean",entry,paths.length,"files",seconds());for(const path of hit.slice(0,5))console.log("   ",path);if(hit.length)bad++;
 }catch(error){bad++;console.log("REFUSED",entry,seconds());console.log("   ",String((error as Error).message).slice(0,2200));}
}
process.exit(bad?1:0);
