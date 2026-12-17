import {test} from "bun:test";
import {join,dirname,normalize} from "node:path";
import {readFileSync,writeFileSync} from "node:fs";

/** 🕸️ Marks which audited crates lie in the path-dependency closure (normal and build dependencies) of every `🧩️component` cdylib, i.e. the wasm release build; reads the result of `source-boundary-audit.test.ts`. */
const root=process.env.SEMIO_ROOT??"/Users/ueli/Documents/semio",out=join(root,".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/🗑️generated/boundary-audit");
test("release closure",()=>{
 const rows:any[]=JSON.parse(readFileSync(join(out,"results.json"),"utf8")),toml=(path:string):any=>(Bun as any).TOML.parse(readFileSync(path,"utf8"));
 const ws=toml(join(root,"Cargo.toml")).workspace?.dependencies??{},bydir=new Map(rows.map(row=>[dirname(join(root,row.manifest)),row]));
 const deps=(row:any):string[]=>{
  const dir=dirname(join(root,row.manifest)),t=toml(join(root,row.manifest)),found:string[]=[],add=(name:string,spec:any,base:string)=>{
   if(typeof spec!=="object")return;
   if(spec.workspace){const w=ws[name];if(w&&typeof w==="object"&&w.path)found.push(normalize(join(root,w.path)));}
   else if(spec.path)found.push(normalize(join(base,spec.path)));
  };
  for(const section of ["dependencies","build-dependencies"])for(const [name,spec] of Object.entries(t[section]??{}))add(name,spec,dir);
  for(const target of Object.values<any>(t.target??{}))for(const [name,spec] of Object.entries(target.dependencies??{}))add(name,spec,dir);
  return found;
 };
 const entries=rows.filter(row=>row.manifest.endsWith("🧩️component/📦️packages/🦀️rust/Cargo.toml")),seen=new Set<string>(),stack=entries.map(row=>dirname(join(root,row.manifest)));
 while(stack.length){const dir=stack.pop()!;if(seen.has(dir)||!bydir.has(dir))continue;seen.add(dir);stack.push(...deps(bydir.get(dir)));}
 const names=[...seen].map(dir=>bydir.get(dir).name).sort();
 writeFileSync(join(out,"release-closure.json"),JSON.stringify(names));
 console.log("entries",entries.length,"closure",names.length);
 for(const row of rows.filter(row=>row.prodPct>=0.97&&names.includes(row.name)))console.log(`${(row.prodPct*100).toFixed(1)}% ${row.name} ${row.manifest}`);
});
