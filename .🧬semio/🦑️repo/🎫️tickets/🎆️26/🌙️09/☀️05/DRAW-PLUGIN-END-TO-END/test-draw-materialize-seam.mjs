import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {mkdir} from "node:fs/promises";
const ticket=dirname(fileURLToPath(import.meta.url)),lane=join(ticket,"🗑️generated/n1/debug/build"),out=join(ticket,"🗑️generated/draw-materialize-seam");
await mkdir(out,{recursive:true});
const dirs=new Set(),files=new Map();
for await(const path of new Bun.Glob("**/*.{rmeta,rlib,dylib}").scan({cwd:lane,absolute:true})){dirs.add(dirname(path));files.set(path.split("/").at(-1),path)}
const deps={semio_framework_value:"af166ff9919b9912",semio_framework_value_native_receiving_original:"8c9d91c02ee813da"};
const args=["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc","--edition=2021","--crate-type=lib","--emit=metadata","-Awarnings",join(ticket,"draw-materialize-seam-type.rs"),"-o",join(out,"seam.rmeta")];
for(const [name,hash] of Object.entries(deps)){const file=files.get("lib"+name+"-"+hash+".rmeta");if(!file)throw Error("missing "+name);args.push("--extern",name+"="+file)}
for(const dir of dirs)args.push("-L","dependency="+dir);
const turn=Bun.spawnSync(args,{stdout:"inherit",stderr:"inherit"});if(turn.exitCode)process.exit(turn.exitCode);
console.log("Original typed receiver function pointer and Source-witness lifetimes typecheck.");
