import{readdirSync,readFileSync}from"node:fs";
import{join}from"node:path";
const root=join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"),terms=/preflightRepositoryCompilerBackingV1|CompilerBacking|preflight.*Backing|compiler.*preflight/i;
function walk(dir:string){for(const e of readdirSync(dir,{withFileTypes:true})){const p=join(dir,e.name);if(e.isDirectory()){if(/test|fixtures/i.test(e.name))continue;walk(p);}else if(p.endsWith(".ts")){const lines=readFileSync(p,"utf8").split("\n"),found=lines.flatMap((s,i)=>terms.test(s)?[`${i+1}: ${s.slice(0,1200)}`]:[]);if(found.length)console.log(p.slice(root.length)+"\n"+found.join("\n"));}}}
const base=join(process.cwd(),"🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage");for(const f of ["🔌️backends/📋️contract/🟦️.ts","🌐️platform/🟦️.ts","📁️directory/🟦️.ts"]){try{console.log(f+"\n"+readFileSync(join(base,f),"utf8").slice(0,2000));}catch(e){console.log(String(e));}}
