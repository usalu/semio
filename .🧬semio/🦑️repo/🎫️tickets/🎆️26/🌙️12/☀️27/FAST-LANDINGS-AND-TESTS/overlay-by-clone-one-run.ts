/** ⏱️ One `repo stage test` of a stage through the copy of the framework this is given, every line with its second. Usage: bun overlay-by-clone-one-run.ts <checkout the code is read from> <stage name> <test file>... */
import {join} from "node:path";
import {homedir} from "node:os";
const live=join(homedir(),"Documents/semio"),[code,stage,...files]=process.argv.slice(2) as [string,string,...string[]],begin=Date.now();
const say=(line:string):void=>console.log(((Date.now()-begin)/1000).toFixed(1).padStart(7)+" "+line);
const {runStageCliV1}=await import(join(code,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/⌨️command/🟦️.ts"));
const exit=await runStageCliV1(live,["test",join(homedir(),".local/share/semio",stage),...files,"--language","en"],process.env,say,{directory:live,notice:say,run:{overlayBase:join(homedir(),".l/oc-anew")}});
say("exit "+exit);
process.exit(exit);
