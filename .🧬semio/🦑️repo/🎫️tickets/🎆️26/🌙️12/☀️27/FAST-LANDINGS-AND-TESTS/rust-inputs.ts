/** 🦀️ What makes the Rust gate of a stage depend on every file: the touched crates, their closure and the sources whose reads cannot be listed. Usage: bun rust-inputs.ts <stage> */
import {readFileSync,readdirSync} from "node:fs";
const root=process.cwd(),B=root+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";
const stage=JSON.parse(readFileSync(process.argv[2]+"/stage.json","utf8")),paths=Object.keys(stage.bases).filter(p=>/\.rs$|Cargo\.(toml|lock)$/u.test(p));
console.log("rust paths in stage",paths.length,paths.map(p=>p.split("/").slice(-4).join("/")));
const {rustGraphV1,rustTouchedCratesV1,rustClosureV1,rustMountedRootsByCrateV1}=await import(B+"🦀️rust-change/🟦️.ts"),{landRustReadsV1}=await import(B+"🚉️land/🧾️unlisted/🟦️.ts");
const g=rustGraphV1(root),touched=rustTouchedCratesV1(g,paths);console.log("touched",touched);
const crates=new Set<string>([...touched,...rustClosureV1(g,touched).map((r:any)=>r.crate)]);for(const c of crates)for(const n of g.dependencies.get(c)??[])crates.add(n);
const roots=rustMountedRootsByCrateV1(g,crates);let n=0;const bad:string[]=[];
for(const c of crates){const home=g.directories.get(c);for(const f of [home,...roots.get(c)??[]]){if(f===undefined||f.endsWith(".rs"))continue;const st=[f];while(st.length){const d=st.pop()!;let rows;try{rows=readdirSync(d,{withFileTypes:true});}catch{continue;}for(const r of rows){const p=d+"/"+r.name;if(r.isDirectory()){if(!["target","node_modules",".git",".cache"].includes(r.name))st.push(p);}else if(r.name.endsWith(".rs")){n++;if(!landRustReadsV1(root,p,readFileSync(p,"utf8"),home??f).listed)bad.push(p);}}}}}
console.log("crates",crates.size,"sources",n,"unlisted",new Set(bad).size);for(const p of [...new Set(bad)].slice(0,40))console.log(" ",p.split("/").slice(-6).join("/"));
