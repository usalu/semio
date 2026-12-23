/** 📏️ Prints the manifest of every crate the Shooting component depends on, following path and workspace dependencies. Run from the repo root with bun. */
import {existsSync,readFileSync} from "node:fs";
import {dirname,join,normalize} from "node:path";
const read=(path:string):any=>Bun.TOML.parse(readFileSync(path,"utf8")),seen=new Set<string>();
const rootOf=(path:string,toml:any):string=>{
 if(toml.workspace)return path;
 if(toml.package?.workspace)return normalize(join(dirname(path),toml.package.workspace,"Cargo.toml"));
 for(let folder=dirname(path);;folder=dirname(folder)){const candidate=join(folder,"Cargo.toml");if(candidate!==path&&existsSync(candidate)&&read(candidate).workspace)return candidate;if(folder===".")return "Cargo.toml";}
};
const queue=["🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/📦️packages/🦀️rust/Cargo.toml"];
for await(const path of new Bun.Glob("✏️s/🔌️plugins/🎥️shooting/**/Cargo.toml").scan({cwd:"."}))if(!path.includes("/target/"))queue.push(path);
while(queue.length){
 const path=normalize(queue.pop()!);if(seen.has(path)||!existsSync(path))continue;
 const toml=read(path);seen.add(path);
 const root=rootOf(path,toml),shared=read(root).workspace?.dependencies??{};
 for(const table of [toml,...Object.values(toml.target??{}) as any[]])for(const kind of ["dependencies","build-dependencies"])for(const [name,raw] of Object.entries(table[kind]??{}) as [string,any][]){
  const inherited=raw?.workspace,spec=inherited?shared[name]:raw;
  if(spec?.path)queue.push(join(dirname(inherited?root:path),spec.path,"Cargo.toml"));
 }
}
console.log([...seen].sort().join("\n"));
