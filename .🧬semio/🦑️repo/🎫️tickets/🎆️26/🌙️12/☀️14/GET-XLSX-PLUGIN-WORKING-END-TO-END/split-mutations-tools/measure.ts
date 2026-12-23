import {limitsReadCrateV1,limitsMeasureCrateV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts";
import {readdirSync} from "node:fs";
import {join} from "node:path";
const root="/private/tmp/claude-501/s/738254330466/scratchpad/split-mutations/mirror",found:string[]=[];
const walk=(p:string):void=>{for(const e of readdirSync(join(root,p),{withFileTypes:true})){if(e.isDirectory()&&e.name!=="target"&&e.name!=="node_modules")walk(p+"/"+e.name);else if(e.name==="Cargo.toml")found.push(p+"/"+e.name);}};
walk("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx");
for(const manifest of found.sort()){
 const crate=limitsReadCrateV1(root,manifest);if(!crate)continue;
 if(!/mutations|mutation-plan|canonical-edit|data-region|line-edit|cell-formats|drawings|sheet-annotations|vocabulary|formula$|array-anchor$/.test(crate.name)||/strict|transitional/.test(crate.name))continue;
 const c=await limitsMeasureCrateV1(root,crate,{kinds:["lib","build"]});
 if(!c){console.log(crate.name,"NOT MEASURED");continue;}
 if(/base-mutations$/.test(crate.name))for(const f of c.files)console.log("F",f.lines,f.path.split("subsets/")[1]);
 console.log(crate.name.replace("semio-s-artifact-stdio-xlsx-",""),Object.entries(c.source).map(([k,v])=>k+"="+v!.value).join(" "),"lines="+c.lines,"physical="+c.physical.files.value+"/"+c.physical.bytes.value);
}
