import {readFileSync} from "node:fs";
import {resolve} from "node:path";
const {testFileCargoTargetManifestsV1,testFileCargoSelectionV1}=await import(process.cwd()+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧭️runner/🟦️.ts");
const {routeTestFilesV1}=await import(process.cwd()+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🟦️.ts");
const base="✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/";
for(const [artifact,manifest,tool] of [["🧱️grid3d","🌐️scene-internals/🧪️tests/🔬️unit/📦️packages/🦀️rust/Cargo.toml","🪣️fill"],["🧊️3d","🧪️tests/🔬️unit/📦️packages/🦀️rust/Cargo.toml","📑️fill"]]){
 const b=base+artifact+"/🏅️standards/🔖️1/🪆️subsets/✳️any/",m=b+"🧬️schema/"+manifest,f=b+"✏️editor/🎭️modes/✏️edit/🛠️tools/"+tool+"/🧪️tests/🔬️unit/🦀️.rs";
 const index=testFileCargoTargetManifestsV1([m],p=>{try{return readFileSync(resolve(p),"utf8")}catch{return null}});
 const policy=JSON.parse(readFileSync("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🔣️.json","utf8"));const domains:string[]=[];try{testFileCargoSelectionV1(f,p=>{try{return readFileSync(resolve(p),"utf8")}catch{return null}},policy,(nearest,domain)=>{domains.push(domain);return m.startsWith(domain+"/")?[m]:[]})}catch{};
 const routes=routeTestFilesV1(process.cwd(),[f],new Map());
 console.log(JSON.stringify({artifact,certain:index.certain.get(f),domains,owner:m,selection:routes[0]?.selection}));
}
