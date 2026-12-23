/** 🔗️ Lists every crate that inherits a dependency its own workspace root does not declare. Run from the repo root with bun. */
import {existsSync,readFileSync} from "node:fs";
import {dirname,join,normalize} from "node:path";
const tables=(toml:any):any[]=>[toml,...Object.values(toml.target??{})],roots=new Map<string,any>();
const read=(path:string):any=>Bun.TOML.parse(readFileSync(path,"utf8"));
let count=0,missing=0;
for await(const path of new Bun.Glob("{🧰️framework,✏️s,🌎️hub}/**/Cargo.toml").scan({cwd:".",dot:false})){
 if(/node_modules|\/target\//.test(path))continue;
 const toml=read(path);count++;
 let root=toml.workspace?path:"";
 if(toml.package?.workspace)root=normalize(join(dirname(path),toml.package.workspace,"Cargo.toml"));
 for(let folder=dirname(path);!root;folder=dirname(folder)){const candidate=join(folder,"Cargo.toml");if(existsSync(candidate)&&read(candidate).workspace)root=candidate;if(folder===".")break;}
 if(!existsSync(root)){missing++;console.log(`NO ROOT ${path} -> ${root}`);continue;}
 if(!roots.has(root))roots.set(root,read(root).workspace?.dependencies??{});
 for(const table of tables(toml))for(const kind of ["dependencies","dev-dependencies","build-dependencies"])for(const [name,spec] of Object.entries(table[kind]??{}) as [string,any][]){
  if(spec?.workspace&&!(name in roots.get(root))){missing++;console.log(`MISSING ${name} in ${root} for ${path}`);}
  if(spec?.path&&!existsSync(join(dirname(path),spec.path,"Cargo.toml"))){missing++;console.log(`NO CRATE ${name} at ${spec.path} for ${path}`);}
 }
}
console.log(`${count} manifests, ${missing} problems`);
