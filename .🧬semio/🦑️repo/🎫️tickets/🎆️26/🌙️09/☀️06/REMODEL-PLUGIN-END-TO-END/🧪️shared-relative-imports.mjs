import { readdirSync, readFileSync, statSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, relative, resolve, extname } from "node:path";
const ts = createRequire(process.cwd() + "/package.json")("typescript");
const root = resolve(process.argv[2] ?? process.cwd());
const roots = process.argv.length > 3 ? process.argv.slice(3) : ["🧰️framework/🔨️modules/🖱️ui", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer"];
const suffixes = [".ts",".tsx",".js",".jsx",".mjs",".cjs",".json"];
const files = [];
function walk(dir) { for(const ent of readdirSync(dir,{withFileTypes:true})) { const path=join(dir,ent.name); if(ent.isDirectory()) { if(!["node_modules",".cache","🗑️generated","📦️packages"].includes(ent.name)) walk(path); } else if(ent.isFile() && /\.[cm]?[jt]sx?$/u.test(ent.name)) files.push(path); } }
for(const r of roots) walk(join(root,r));
const isFile = p => { try { return statSync(p).isFile(); } catch { return false; } };
const missing=[];
for(const file of files) {
 const source=readFileSync(file,"utf8");
 for(const row of ts.preProcessFile(source,true,true).importedFiles) {
  const spec=row.fileName.split("?",1)[0].split("#",1)[0]; if(!spec.startsWith("."))continue;
  const target=resolve(dirname(file),spec),ext=extname(target);
  const choices=[target,...suffixes.map(x=>target+x),...suffixes.map(x=>join(target,"index"+x))];
  if([".js",".jsx",".mjs"].includes(ext)) choices.push(target.slice(0,-ext.length)+".ts",target.slice(0,-ext.length)+".tsx");
  if(!choices.some(isFile)) missing.push({source:relative(root,file),line:source.slice(0,row.pos).split("\n").length,spec,target:relative(root,target)});
 }
}
console.log(JSON.stringify({root,scanned:files.length,missing},null,2));
