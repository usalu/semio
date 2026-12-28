/** 🖼️ Bundles the renderer's main entries from live, optionally with stages laid over it, and names every missing file and missing export; writes nothing.
 * Usage, from the checkout root: bun ui-bundle-check.ts [stage folder...] ; exit 0 = all bundle. A missing file hides missing exports behind it, so run it again after each repair. */
import {existsSync,readFileSync,readdirSync} from "node:fs";import {relative,join,dirname,resolve} from "node:path";
const root=process.cwd(),stages=process.argv.slice(2).map(s=>resolve(s,"tree")),renderer="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer",engine=readdirSync(renderer).find(name=>name.endsWith("engine"))!;
const entries=["🏛️ShellHost/🟦️.tsx","🌐️World3dHost/🟦️.tsx","🗣️Interpreter/🟦️.tsx"].map(name=>join(renderer,engine,"🧱️elements",name)).filter(existsSync);
const over=(path:string)=>stages.map(s=>join(s,path)).findLast(existsSync),seen=new Map<string,string>();let bad=0;
for(const entry of entries){
 const result=await Bun.build({entrypoints:["./"+entry],target:"browser",packages:"external",external:["*.wasm","*.css","*.svg","*.png","*.glb","*.woff2"],throw:false,plugins:stages.length?[{name:"stages",setup(b){
  b.onResolve({filter:/^\.\.?\//},a=>{const path=resolve(dirname(a.importer||join(root,"x")),a.path);if(existsSync(path))return undefined;return over(relative(root,path))?{path}:undefined;});
  b.onLoad({filter:/\.(tsx?|json)$/},a=>{const path=over(relative(root,a.path));return path?{contents:readFileSync(path,"utf8"),loader:a.path.endsWith(".json")?"json":a.path.endsWith("x")?"tsx":"ts"}:undefined;});
 }}]:[]});
 const errors=result.logs.filter(row=>row.level==="error");if(!result.success)bad++;
 console.log(entry.split("🧱️elements/")[1],result.success?"bundles":"FAILS");
 for(const row of errors)seen.set(String(row.message)+" <- "+relative(root,row.position?.file??"").split("🧱️elements/").at(-1),"");
}
for(const text of seen.keys())console.log("  -> "+text);
process.exit(bad?1:0);
