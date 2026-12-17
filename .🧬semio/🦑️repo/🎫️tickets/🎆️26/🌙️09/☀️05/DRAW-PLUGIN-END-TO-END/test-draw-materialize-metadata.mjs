import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
const ticket=dirname(fileURLToPath(import.meta.url)),lane=join(ticket,"🗑️generated/n1/debug/build"),out=join(ticket,"🗑️generated/draw-materialize-graph"),compose=join(ticket,"🗑️generated/performance-dec10/draw-compose-local-candidate");
const dirs=new Set([out,compose]),files=new Map();
for await(const path of new Bun.Glob("**/*.{rmeta,rlib,dylib}").scan({cwd:lane,absolute:true})){dirs.add(dirname(path));files.set(path.split("/").at(-1),path)}
const path=(name,hash)=>{const file=files.get("lib"+name+"-"+hash+".rmeta");if(!file)throw Error("missing "+name);return file};
const deps={semio_framework_pack_json:join(out,"libsemio_framework_pack_json.rmeta"),semio_framework_value:path("semio_framework_value","af166ff9919b9912"),semio_framework_value_native_owned:path("semio_framework_value_native_owned","a97be31ad995085c"),semio_s_artifact_draw_drawing_mutations:join(compose,"libsemio_s_artifact_draw_drawing_mutations.rmeta")};
function compile(name,source,external){const args=["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc","--edition=2021","--crate-type=lib","--crate-name",name,"--emit=metadata","-Awarnings",join(out,source),"-o",join(out,"lib"+name+".rmeta")];for(const [n,p] of Object.entries(external))args.push("--extern",n+"="+p);for(const d of dirs)args.push("-L","dependency="+d);const r=Bun.spawnSync(args,{stdout:"inherit",stderr:"inherit"});if(r.exitCode)process.exit(r.exitCode)}
compile("semio_draw_member_materialize","native.rs",deps);
compile("semio_draw_member_decode","decode.rs",{...deps,semio_draw_member_materialize:join(out,"libsemio_draw_member_materialize.rmeta")});
console.log("Both exact staged Draw wrappers typecheck with the modified framework receiving seam.");
