import {join} from "node:path";
import {homedir} from "node:os";
import {readFileSync} from "node:fs";
import {pathToFileURL} from "node:url";
const mesh=await import(pathToFileURL(join(homedir(),"Library","Application Support","semio","fleet","mesh","mesh.mjs")).href);
const healer=await import(pathToFileURL("/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🟨️.mjs").href);
const directory=join(homedir(),"Library","Application Support","semio","fleet","mesh"),origin=JSON.parse(readFileSync(join(directory,"origin.json"),"utf8")),storeRoot=origin.storeRoot;
const digest=healer.healPinnedV1(storeRoot,Date.now(),0),bootVersion=healer.healPinnedBootVersionV1(storeRoot,digest);
const [peer,go]=process.argv.slice(2);
console.log(JSON.stringify({digest,bootVersion,storeRoot}));
if(go!=="go")process.exit(0);
const entry=mesh.meshReadStoreV1(storeRoot).roster.find(row=>row.originId===peer);
if(entry===undefined){console.log("not in roster");process.exit(2);}
const stream=stdin=>{(async()=>{for(const chunk of mesh.meshAdoptStreamV1(join(storeRoot,"v1","bootstrap","code",digest))){if(!stdin.write(chunk))await new Promise(done=>{stdin.once("drain",done);});}stdin.end();})().catch(()=>{stdin.destroy();});};
const outcome=await mesh.meshCallV1({peer:entry,verb:"adopt",args:[digest],directory,stdin:stream,timeoutSeconds:900});
console.log(JSON.stringify({status:outcome.status,answer:outcome.answer,error:outcome.error}).slice(0,1500));
