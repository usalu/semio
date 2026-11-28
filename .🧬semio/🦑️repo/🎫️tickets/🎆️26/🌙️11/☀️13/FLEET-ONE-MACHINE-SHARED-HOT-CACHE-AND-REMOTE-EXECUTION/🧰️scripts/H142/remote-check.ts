import {existsSync,mkdirSync,realpathSync} from "node:fs";
import {join,resolve} from "node:path";
const root=realpathSync(process.cwd()),[toolStage,...rest]=process.argv.slice(2);
if(toolStage===undefined||rest.length===0){console.error("usage: bun remote-check.ts <tool-stage-dir> <stage-dir-to-check> [repo land options]");process.exit(2);}
const land="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land",live=await import(join(root,land,"🟦️.ts")),gates=await import(join(root,land,"🔬️gates/🟦️.ts"));
const changeset=live.landChangesetV1(resolve(toolStage)),overlay=join(live.landOverlayBaseV1(root,process.env),"tool-"+process.pid);
mkdirSync(overlay,{recursive:true});
await gates.landBuildOverlayV1(root,overlay,changeset);
if(!existsSync(join(overlay,land,"🛰️remote/🟦️.ts")))throw Error("the tool stage lacks the fleet gate");
const command=await import(join(overlay,land,"⌨️command/🟦️.ts"));
process.exit(await command.runLandCliV1(root,["check",...rest],process.env));
