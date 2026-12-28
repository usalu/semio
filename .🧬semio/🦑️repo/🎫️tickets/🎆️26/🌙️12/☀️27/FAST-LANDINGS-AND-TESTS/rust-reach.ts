/** 🦀️ How far the Rust inputs of a landing reach: crates, folders to walk and their number of files by the git index, without reading a source. Usage: bun rust-reach.ts <stage> */
import {readFileSync} from "node:fs";import {execFileSync} from "node:child_process";
const root=process.cwd(),B=root+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/",t0=performance.now(),at=()=>Math.round(performance.now()-t0)+" ms";
const {rustGraphV1,rustTouchedCratesV1,rustClosureV1,rustMountedRootsByCrateV1}=await import(B+"🦀️rust-change/🟦️.ts");
const paths=Object.keys(JSON.parse(readFileSync(process.argv[2]+"/stage.json","utf8")).bases);
const g=rustGraphV1(root);console.log("graph",at(),"crates",g.directories.size);
const touched=rustTouchedCratesV1(g,paths),crates=new Set<string>([...touched,...rustClosureV1(g,touched).map((r:any)=>r.crate)]),up=crates.size;for(const c of crates)for(const n of g.dependencies.get(c)??[])crates.add(n);
console.log("touched",touched.length,"with dependants",up,"with their needs",crates.size,at());
const roots=rustMountedRootsByCrateV1(g,crates),folders=[...new Set([...crates].flatMap(c=>[g.directories.get(c),...roots.get(c)??[]]).filter((f):f is string=>f!==undefined&&!f.endsWith(".rs")))].sort(),top=folders.filter((f,i)=>!folders.slice(0,i).some(o=>f.startsWith(o+"/")));
const files=execFileSync("git",["-c","core.quotepath=off","ls-files","--",...top],{encoding:"utf8",maxBuffer:1<<28}).split("\n").filter(f=>f.endsWith(".rs"));
console.log("folders",folders.length,"disjoint",top.length,"tracked .rs files",files.length,at());
const by=new Map<string,number>();for(const f of files){const k=f.split("/").slice(0,3).join("/");by.set(k,(by.get(k)??0)+1);}console.log([...by].sort((a,b)=>b[1]-a[1]).slice(0,8));
