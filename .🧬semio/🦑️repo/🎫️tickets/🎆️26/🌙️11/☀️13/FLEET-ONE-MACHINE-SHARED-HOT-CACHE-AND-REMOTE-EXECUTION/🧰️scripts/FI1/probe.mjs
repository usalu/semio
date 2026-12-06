import {mkdirSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const [tree]=process.argv.slice(2);
if(!tree||!tree.includes("/.l/"))throw Error("usage: probe.mjs <overlay framework root under ~/.l>");
const library=join(tree,"🛍️products","🦑️repo","🔨️modules","📚️library"),probe=join(library,"🏗️build","🧷️format-stamps","🗑️probe-fi1");
mkdirSync(probe,{recursive:true});
writeFileSync(join(probe,"schema.json"),"{}\n");
writeFileSync(join(probe,"module.mjs"),'import schema from "./schema.json" with {type:"json"};\nexport const policy=schema.definitions.ReusePolicy.const;\n');
try{
 const fault=await import(join(probe,"module.mjs")).then(()=>undefined,error=>error);
 const stamps=await import(pathToFileURL(join(library,"🏗️build","🧷️format-stamps","🟨️.mjs")).href);
 const classified=stamps.staleImplementationOfV1(fault);
 const surface=await import(pathToFileURL(join(library,"⚡️caching","🚀️bootstrap","🔌️nx-plugin","📤️arguments","🧯️surface","🟨️.mjs")).href);
 const refusals=await import(pathToFileURL(join(tree,"🔨️modules","📁️filesystem","🧾️observation","🔁️churn","🧾️refusals","🟦️.ts")).href);
 const lines=[],original=process.stderr.write.bind(process.stderr);process.stderr.write=chunk=>{lines.push(String(chunk));return true;};
 const watcher={seen:new Set(),sample(){},stop(){}};
 try{await surface.surfaceOwnerFailureV1({projectName:"owner",targetName:"probe"},{error:fault,watcher});}finally{process.stderr.write=original;}
 const text=lines.join(""),restart=refusals.failureChurnOfTailsV1([{task:"owner:probe",text}]);
 console.log(JSON.stringify({fault:fault?.name,origin:classified?.origin??null,taskTailClass:refusals.declaredRefusalClassOfTextV1(text)?.id??null,runExit:restart===undefined?1:75}));
}finally{rmSync(probe,{recursive:true,force:true});}
