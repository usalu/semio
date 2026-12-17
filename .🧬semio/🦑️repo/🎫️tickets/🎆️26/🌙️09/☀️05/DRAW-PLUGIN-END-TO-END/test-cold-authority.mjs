import {dirname,join,resolve} from "node:path";
import {fileURLToPath} from "node:url";
const ticket=dirname(fileURLToPath(import.meta.url));
const lane=resolve(".cache/b/r/m/u/l/pf4b90/debug/build");
const dir=join(ticket,"🗑️generated/cold-authority");
const source=join(dir,"test.rs");
await Bun.write(source,"#[path = "+JSON.stringify(join(dir,"owner.rs"))+"] mod extracted;\n"+await Bun.file(join(ticket,"cold-authority-native.rs")).text());
const dirs=new Set(),artifacts=new Map();
for await(const p of new Bun.Glob("**/*.{rlib,rmeta,dylib}").scan({cwd:lane,absolute:true})){dirs.add(dirname(p));artifacts.set(p.split("/").at(-1),p)}
const names={semio_framework:"e35f7ebee020c378",semio_framework_hash:"47ee9631cd85838c",semio_os_kernel:"4b032ce937fc4e7a"};
const args=["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc","--edition=2021","--test",source];
for(const [name,hash] of Object.entries(names)){for(const ext of ["rmeta","rlib"]){const file=artifacts.get("lib"+name+"-"+hash+"."+ext);if(!file)throw Error("Missing "+name+" "+ext);args.push("--extern",name+"="+file)}}
for(const dir of dirs)args.push("-L","dependency="+dir);
const out=join(dir,"test");args.push("-o",out);
const compile=Bun.spawnSync(args,{stdout:"inherit",stderr:"inherit"});if(compile.exitCode)process.exit(compile.exitCode);
const run=Bun.spawnSync([out],{stdout:"inherit",stderr:"inherit"});process.exit(run.exitCode);
