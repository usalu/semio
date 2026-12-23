import {existsSync,readFileSync} from "node:fs";
import {resolve,join,dirname,relative} from "node:path";
const base=process.argv[2]??".";const seen=new Set<string>(),bad:string[]=[];const workspaces=new Map<string,any>();
const toml=(d:string)=>Bun.TOML.parse(readFileSync(join(d,"Cargo.toml"),"utf8")) as any;
const visit=(dir:string,from:string)=>{if(seen.has(dir))return;seen.add(dir);if(!existsSync(join(dir,"Cargo.toml"))){bad.push(`manifest ${relative(base,dir)} <- ${relative(base,from)}`);return;}
 const d=toml(dir);const ws=d.workspace??{};for(const m of ws.members??[])if(!m.includes("*"))visit(resolve(dir,m),dir);
 for(const v of Object.values<any>(ws.dependencies??{}))if(v?.path)visit(resolve(dir,v.path),dir);
 const tables=[d,...Object.values<any>(d.target??{})];for(const t of tables)for(const k of ["dependencies","dev-dependencies","build-dependencies"])for(const [n,v] of Object.entries<any>(t[k]??{})){if(v?.path)visit(resolve(dir,v.path),dir);if(v?.workspace){let w=dir;if(d.package?.workspace)w=resolve(dir,d.package.workspace);else while(!toml(w).workspace&&w!==dirname(w)){w=dirname(w);while(!existsSync(join(w,"Cargo.toml")))w=dirname(w);}if(!existsSync(join(w,"Cargo.toml")))continue;const dep=toml(w).workspace?.dependencies?.[n];if(!dep)bad.push(`workspace-dependency ${n} absent from ${relative(base,w)} <- ${relative(base,dir)}`);else if(dep.path)visit(resolve(w,dep.path),dir);}}
 for(const t of [d.lib,...(d.bin??[]),...(d.test??[]),...(d.bench??[]),...(d.example??[])])if(t?.path&&!existsSync(resolve(dir,t.path)))bad.push(`source ${relative(base,resolve(dir,t.path))} <- ${relative(base,dir)}`);};
visit(resolve(base),resolve(base));
console.log("manifests",seen.size,"problems",bad.length);for(const b of [...new Set(bad)].slice(0,60))console.log(b);
