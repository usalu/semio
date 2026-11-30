/** 🧪️ H318: runs test files of a stage as the land gate does, ONE process on this machine, in a scratch overlay (live files untouched). usage (cwd = checkout): bun local-tests.ts <stage-dir> <out.json> <live-test-path>... */
import {realpathSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
const root=realpathSync(process.cwd()),[stage,out,...files]=process.argv.slice(2);
const land="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land";
const live=await import(join(root,land,"🟦️.ts")),gates=await import(join(root,land,"🔬️gates/🟦️.ts"));
const changeset=live.landChangesetV1(resolve(stage));
const overlay=gates.landOverlayRootV1(live.landOverlayBaseV1(root),"H318-tests");
const began=Date.now();
try{
 await gates.landBuildOverlayV1(root,overlay,changeset);
 const result=await gates.landTestsV1({overlay,files});
 writeFileSync(out,JSON.stringify({passed:result.passed,seconds:(Date.now()-began)/1000,lines:result.lines.slice(0,40),notVerified:result.notVerified,expired:result.expired},null,1));
 console.log(result.passed?"passed":"failed",files.length,"files",(Date.now()-began)/1000,"s");
 process.exitCode=result.passed?0:1;
}finally{await gates.landRemoveOverlayV1(overlay);}
