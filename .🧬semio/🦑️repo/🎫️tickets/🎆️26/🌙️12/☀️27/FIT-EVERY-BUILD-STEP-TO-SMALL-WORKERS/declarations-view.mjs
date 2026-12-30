/** 🪟️ Prototype of a check that reads declarations: lays a view folder with the given sources as they are and, for everything they load, the declaration text under the same file name, so that no import changes. Usage: bun declarations-view.mjs <view folder> <source>..., from the repository root; prints what the view holds. */
import {readFileSync,writeFileSync,mkdirSync,existsSync,statSync,rmSync,symlinkSync,copyFileSync} from "node:fs";
import {dirname,join,normalize} from "node:path";
import ts from "/Users/ueli/Documents/semio/node_modules/typescript/lib/typescript.js";
const [view,...given]=process.argv.slice(2),changed=new Set(given),pattern=/(?:\bfrom\s*|\bimport\s*\(\s*|\bimport\s*)["'](\.{1,2}\/[^"'\n]+)["']/g;
if(!view.includes("/bounded-mirrors/declarations-view"))throw new Error("the view must lie below bounded-mirrors/declarations-view");
rmSync(view,{recursive:true,force:true});
const resolve=(from,to)=>{const base=normalize(join(dirname(from),to));for(const tail of ["",".ts",".tsx","/index.ts"]){const path=base+tail;if(existsSync(path)&&statSync(path).isFile()){if(/\.(m|c)?js$/.test(path)){const d=path.replace(/\.(m|c)?js$/,(_,k)=>".d."+(k??"")+"ts");return existsSync(d)?[d,path]:[path];}return [path];}}return [];};
const todo=[...changed],seen=new Set();let sources=0,declared=0,open=0,bytes=0,before=0;
while(todo.length){
 const path=todo.pop();if(seen.has(path))continue;seen.add(path);
 mkdirSync(dirname(join(view,path)),{recursive:true});
 if(!/\.(ts|tsx|mts)$/.test(path)){copyFileSync(path,join(view,path));continue;}
 const text=readFileSync(path,"utf8");let out=text;
 if(!changed.has(path)&&!/\.d\.m?ts$/.test(path)){const made=ts.transpileDeclaration(text,{fileName:path,reportDiagnostics:true,compilerOptions:{isolatedDeclarations:true,declaration:true,target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.ESNext,allowImportingTsExtensions:true,strict:true}});if((made.diagnostics??[]).some(row=>row.code>=9000)){open++;out=process.env.OPEN_FILES==="source"?text:made.outputText;}else out=made.outputText;declared+=out===text?0:1;}
 else sources++;
 out=out===text?out:out.replace(/\\u([0-9A-Fa-f]{4})/g,(_,code)=>String.fromCharCode(parseInt(code,16)));
 before+=text.length;bytes+=out.length;writeFileSync(join(view,path),out);
 for(const hit of out.matchAll(pattern))for(const to of resolve(path,hit[1]))if(!seen.has(to))todo.push(to);
}
symlinkSync("/Users/ueli/Documents/semio/node_modules",join(view,"node_modules"));
writeFileSync(join(view,"check.json"),JSON.stringify({extends:"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/tsconfig.json",compilerOptions:{noEmit:true,incremental:false,composite:false,typeRoots:["/Users/ueli/Documents/semio/node_modules/@types"],pretty:false,noUncheckedSideEffectImports:false},include:[],files:[...changed].map(path=>join(view,path))}));
console.log(`view: ${seen.size} files, ${sources} as source, ${declared} as declaration, ${open} with open exports, ${(bytes/1e6).toFixed(1)} MB of text in place of ${(before/1e6).toFixed(1)}`);
