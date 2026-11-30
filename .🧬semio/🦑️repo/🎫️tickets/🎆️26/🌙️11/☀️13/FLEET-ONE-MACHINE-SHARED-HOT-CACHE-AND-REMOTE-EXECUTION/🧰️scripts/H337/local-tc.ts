/** 🧭️ H337: stage-restricted land typecheck as ONE process on this machine in a scratch overlay (never touches live files). usage (cwd = checkout): bun local-tc.ts <stage-dir> <out.json> */
import {realpathSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
const root=realpathSync(process.cwd()),[stage,out]=process.argv.slice(2);
const land="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land";
const live=await import(join(root,land,"🟦️.ts")),gates=await import(join(root,land,"🔬️gates/🟦️.ts"));
const changeset=live.landChangesetV1(resolve(stage));
const overlay=gates.landOverlayRootV1(live.landOverlayBaseV1(root),"H337-tc");
const paths=changeset.entries.filter((entry:{op:string;path:string})=>entry.op==="write"&&entry.path.endsWith(".ts")).map((entry:{path:string})=>entry.path);
const began=Date.now();
try{
 await gates.landBuildOverlayV1(root,overlay,changeset);
 const result=await gates.landTypecheckV1(overlay,paths,"en");
 writeFileSync(out,JSON.stringify({passed:result.passed,seconds:(Date.now()-began)/1000,files:paths.length,lines:result.lines.slice(0,60)},null,1));
 console.log(result.passed?"passed":"failed",paths.length,"files",(Date.now()-began)/1000,"s");
 process.exitCode=result.passed?0:1;
}finally{await gates.landRemoveOverlayV1(overlay);}
