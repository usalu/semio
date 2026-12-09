import{existsSync,mkdirSync,readFileSync,readdirSync,rmSync,statSync,writeFileSync}from"node:fs";
import{dirname,join,relative,resolve}from"node:path";
import{fileURLToPath,pathToFileURL}from"node:url";
const here=dirname(fileURLToPath(import.meta.url)),landRoot=join(here,"land"),checkRoot=join(here,"🗑️check");
const buildRoot=process.env.LAND_BUILD_ROOT??resolve(here.slice(0,here.indexOf("/.🧬semio")),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const files=[];const walk=directory=>{for(const name of readdirSync(directory)){const full=join(directory,name);if(statSync(full).isDirectory())walk(full);else files.push(relative(landRoot,full));}};
walk(landRoot);
rmSync(checkRoot,{recursive:true,force:true});mkdirSync(checkRoot,{recursive:true});
const target=file=>join(buildRoot,file),staged=file=>join(checkRoot,file);
const specifier=/(from\s*|import\s*\()\s*(["'])(\.{1,2}\/[^"']+)\2/g;
for(const file of files){
 const text=readFileSync(join(landRoot,file),"utf8");
 const rewritten=(file.endsWith(".mjs")?text.replaceAll("import.meta.url",JSON.stringify(pathToFileURL(target(file)).href)):text).replace(specifier,(whole,lead,quote,path)=>{const wanted=resolve(dirname(target(file)),path),relativeToBuild=relative(buildRoot,wanted);const chosen=files.includes(relativeToBuild)?staged(relativeToBuild):wanted;return lead+quote+chosen+quote;});
 mkdirSync(dirname(staged(file)),{recursive:true});writeFileSync(staged(file),rewritten);
}
const missing=[];
for(const file of files)for(const match of readFileSync(staged(file),"utf8").matchAll(/from\s*"(\/[^"]+)"/g)){const path=match[1];if(!existsSync(path))missing.push([file,path]);}
if(missing.length){console.log(JSON.stringify({missing}));process.exit(1);}
const loaded=[];
for(const file of files.filter(file=>(file.endsWith(".mjs")||file.endsWith(".ts"))&&!file.includes("🧪️tests")))try{await import(pathToFileURL(staged(file)).href);loaded.push(file);}catch(error){console.log(JSON.stringify({file,error:String(error)}));process.exit(1);}
console.log(JSON.stringify({loaded:loaded.length,files:files.length}));
