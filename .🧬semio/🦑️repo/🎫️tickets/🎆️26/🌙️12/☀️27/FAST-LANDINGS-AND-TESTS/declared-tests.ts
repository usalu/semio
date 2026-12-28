/** 🧾️ Every declared test of a stage (none cut) and the tests its paths affect, chosen by the landing's own functions with live as the tree beneath. Usage: bun declared-tests.ts <stage folder> <out.json> */
import {join} from "node:path";
const root=process.cwd(),[stage,out]=process.argv.slice(2),build=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const land=await import(build+"/🚉️land/🟦️.ts"),{landDeclaredTestsV1}=await import(build+"/🚉️land/🔬️gates/🟦️.ts"),{landSelectAffectedV1}=await import(build+"/🚉️land/🕸️round/🟦️.ts");
const changeset=land.landChangesetV1(stage!),declared=landDeclaredTestsV1(root,changeset) as readonly string[],paths=changeset.entries.map((entry:{path:string})=>entry.path);
let affected:readonly string[]=[],fault="";try{affected=await landSelectAffectedV1({overlay:root,paths},{language:"en",notice:()=>undefined});}catch(error){fault=String(error).slice(0,300);}
await Bun.write(out!,JSON.stringify({declared,affected:affected.filter(path=>!declared.includes(path)),fault},null,1));console.log(declared.length,affected.length,fault);process.exit(0);
