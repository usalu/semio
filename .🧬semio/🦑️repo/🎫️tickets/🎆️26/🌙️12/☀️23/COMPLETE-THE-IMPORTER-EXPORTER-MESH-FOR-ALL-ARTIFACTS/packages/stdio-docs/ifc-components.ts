import {readFile,writeFile,mkdir,stat} from "node:fs/promises";
import {dirname,join,relative} from "node:path";
const ifc="/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc";
const {renderRustCatalog}=await import(ifc+"/📚️catalog/🛠️extract/🦀️render.ts");
const portable=(a:string,b:string)=>relative(a,b).replaceAll("\\","/"),apply=process.argv.includes("--apply");
const shared=ifc+"/📚️catalog/📦️packages/🦀️rust";
for(const standard of ["🔖️2x3/🪆️subsets/🧱️base","4️⃣4/🪆️subsets/✳️any","🔖️4x3/🪆️subsets/✳️any"]){
  const schema=join(ifc,"🏅️standards",standard,"🧬️schema"),catalog=JSON.parse(await readFile(join(schema,"📚️catalog/🔣️.json"),"utf8"));
  const data=await readFile(join(schema,"📚️catalog/data.rs"),"utf8"),manifest=await readFile(join(schema,"📚️catalog/📦️packages/🦀️rust/Cargo.toml"),"utf8");
  const wanted=[...manifest.matchAll(/components\/(.+?)\/📦️packages/g)].map(m=>m[1]).sort().join();
  let found;
  for(const size of [256,32,48,64,96,100,120,128,150,160,192,200,240,256,300,320,384,400,480,500,512,600,640,750,768,800,900,1000,1024]){
    for(const unit of [1024,1000]){
      let native;try{native=renderRustCatalog(catalog,{maximumSourceBytes:size*unit});}catch{continue;}
      if(native.components.map((c:{folder:string})=>c.folder).sort().join()===wanted){if(native.assembler!==data){const a=native.assembler.split("\n"),b=data.split("\n");const i=a.findIndex((l,j)=>l!==b[j]);console.log("data.rs differs",a.length,b.length,i,(a[i]||"").slice(0,160),"|",(b[i]||"").slice(0,160));if(!standard.includes("4x3"))continue;}found={native,size:size*unit};break;}
    }
    if(found)break;
  }
  if(!found){console.log(standard,"no size reproduces data.rs; wanted",wanted.slice(0,200));continue;}
  console.log(standard,"maximumSourceBytes",found.size,"components",found.native.components.length);
  if(!apply)continue;
  for(const component of found.native.components){
    const source=join(schema,"🧩️components",component.folder,"🦀️.rs"),pkg=join(schema,"🧩️components",component.folder,"📦️packages/🦀️rust");
    if(await stat(source).then(()=>true,()=>false))continue;
    const cargo='[package]\nworkspace = '+JSON.stringify(portable(pkg,ifc))+'\nname = '+JSON.stringify(component.packageName)+'\nversion.workspace = true\nedition.workspace = true\nrust-version.workspace = true\ndescription = "Typed retained IFC catalog declarations."\n\n[package.metadata.semio]\nrole = "library"\n\n[lints]\nworkspace = true\n\n[lib]\npath = "../../🦀️.rs"\n\n[dependencies.semio-s-artifact-stdio-ifc-declarations]\npath = '+JSON.stringify(portable(pkg,shared))+'\n\n';
    await writeFile(source,component.rust);await writeFile(join(pkg,"Cargo.toml"),cargo);
  }
}
