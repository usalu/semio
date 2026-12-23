import {existsSync,readFileSync,readdirSync} from "node:fs";
import {join,relative,resolve,sep} from "node:path";
const root="/Users/ueli/Documents/semio";
const {limitsReadCrateV1,limitsMeasureCrateV1}=await import(root+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts");
const tree=join(process.argv[2],"tree"),plugin="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx";
const read=async(path:string)=>{
 const abs=resolve(path),rel=abs.startsWith(tree+sep)?relative(tree,abs):relative(root,abs);
 for(const base of [tree,root])if(existsSync(join(base,rel)))return new Uint8Array(readFileSync(join(base,rel)));
 return null;
};
const manifests:string[]=[];
const walk=(path:string):void=>{for(const e of readdirSync(join(tree,path),{withFileTypes:true})){if(e.isDirectory())walk(`${path}/${e.name}`);else if(e.name==="Cargo.toml")manifests.push(`${path}/${e.name}`);}};
walk(plugin+"/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor");
manifests.push(plugin+"/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📦️packages/🦀️rust/Cargo.toml");
for(const manifest of [...new Set(manifests)].sort()){
 const crate=limitsReadCrateV1(tree,manifest)??limitsReadCrateV1(root,manifest);
 if(!crate){console.log("unread",manifest);continue;}
 const closure=await limitsMeasureCrateV1(tree,crate,{read,kinds:["lib","build"]});
 if(!closure){console.log("unmeasured",crate.name);continue;}
 console.log(crate.name.replace("semio-s-artifact-stdio-",""),Object.entries(closure.source).map(([a,p]:any)=>`${a}=${p.value}/${p.limit}(${Math.round(100*p.value/p.limit)}%)`).join(" "));
}
