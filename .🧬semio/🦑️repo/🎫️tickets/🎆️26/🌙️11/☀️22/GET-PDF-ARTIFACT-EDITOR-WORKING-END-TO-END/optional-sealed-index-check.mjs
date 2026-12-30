import {readFile,lstat} from "node:fs/promises";
import {join,dirname} from "node:path";
import {fileURLToPath} from "node:url";
const root=dirname(fileURLToPath(import.meta.url)),plan=JSON.parse(await readFile(join(root,"optional-sealed-index.json"),"utf8"));
if(plan.version!==1||!Array.isArray(plan.cases)||plan.cases.length!==11)throw Error("bad manifest");
const names=new Set(),runs=new Set();
for(const c of plan.cases){if(names.has(c.id)||!/^[a-z][a-z0-9-]{0,20}$/u.test(c.run))throw Error("duplicate or invalid name");names.add(c.id);if(runs.has(c.run))throw Error("duplicate fresh-run");runs.add(c.run);for(const file of [c.script,c.journey,c.evidence,...c.oracles]){if(file.includes("/")||!(await lstat(join(root,file))).isFile())throw Error("bad local reference "+file)}const source=await readFile(join(root,c.script),"utf8");if(!source.includes(c.journey)||!source.includes(c.evidence)||!source.includes('"--memory=1400"')||!source.includes("admitAcceptanceSite")||!source.includes("proof.assertUnchanged"))throw Error("wrapper mismatch "+c.id);if(!["required","inconclusive-accepted","inconclusive-refused"].includes(c.timing)||!["staged","blocked-runner-arguments"].includes(c.status)||!c.artifacts.length)throw Error("bad classification "+c.id)}
const touch=plan.cases.find(c=>c.id==="touch-hit"),source=await readFile(join(root,touch.script),"utf8");if(touch.status!=="staged"||!source.includes("\"en-desktop\",\"en-touch-native\",\"en-touch-diagnostic\",\"de-desktop\",\"de-touch-native\",\"de-touch-diagnostic\""))throw Error("touch handler list changed");
console.log(JSON.stringify({cases:plan.cases.length,pathsVerified:true,blocked:[]}));
