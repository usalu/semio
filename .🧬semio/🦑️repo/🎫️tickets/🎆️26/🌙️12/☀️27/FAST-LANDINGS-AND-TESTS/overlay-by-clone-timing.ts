/** ⏱️ One `repo stage test` of the timing stage through live's stage run or through a copy of the framework that holds the staged one, every line with its second. Usage: bun overlay-by-clone-timing.ts <checkout the code is read from> */
import {join} from "node:path";
import {homedir} from "node:os";
const live=join(homedir(),"Documents/semio"),code=process.argv[2]!,base=join(homedir(),".l/oc-anew"),begin=Date.now();
const stage=join(homedir(),".local/share/semio/stage-overlay-is-cloned-anew-timing-stage");
const file="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🐑️clone/🧪️tests/⏱️timing/🟦️.ts";
const say=(line:string):void=>console.log(((Date.now()-begin)/1000).toFixed(1).padStart(7)+" "+line);
const {runStageCliV1}=await import(join(code,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/⌨️command/🟦️.ts"));
const exit=await runStageCliV1(live,["test",stage,file,"--language","en"],process.env,say,{directory:live,notice:say,run:{overlayBase:base}});
say("exit "+exit);
process.exit(exit);
