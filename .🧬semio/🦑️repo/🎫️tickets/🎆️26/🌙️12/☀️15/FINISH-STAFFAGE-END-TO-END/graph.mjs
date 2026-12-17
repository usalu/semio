import {init,parse} from "es-module-lexer";
import {readFileSync,readdirSync} from "node:fs";
import {join,basename} from "node:path";
import assert from "node:assert/strict";
const root=process.argv[2] ?? "🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/📦️packages/🟦️typescript/dist/release";
const entry=basename(readFileSync(join(root,"index.html"),"utf8").match(/<script[^>]+id="staffage-entry"[^>]+src="([^"]+)"/)[1]);
const names=readdirSync(join(root,"assets")).filter(n=>n.endsWith(".js"));
const modules=new Map();
const lazy=new Set();
await init;
for(const name of names.filter(n=>!n.startsWith("🔣"))){
  const code=readFileSync(join(root,"assets",name),"utf8");
  const imports=[];
  for(const item of parse(code)[0]){
    if(!item.n?.startsWith("."))continue;
    const target=basename(item.n);
    assert.ok(names.includes(target),target);
    if(item.d===-1)imports.push(target);
    if(item.d>=0)lazy.add(target);
  }
  modules.set(name,{code,imports});
}
const initial=new Set();
function visit(id){
  if(initial.has(id))return;
  initial.add(id);
  for(const child of modules.get(id)?.imports??[])visit(child);
}
visit(entry);
for(const id of lazy)for(const child of modules.get(id)?.imports??[])lazy.add(child);
for(const id of initial)lazy.delete(id);
for(const marker of ["#version 300 es","KHR_materials_variants","FBXHeaderExtension","semio-stage","staffage volume/v2","Removing hidden surfaces","semio.model/v1"]){
  const holders=[...modules.keys()].filter(name=>modules.get(name).code.includes(marker));
  console.log(marker,holders);
  assert.ok(holders.every(name=>!initial.has(name))&&holders.some(name=>lazy.has(name)),marker);
}
console.log("Initial",initial,"lazy",lazy.size);

