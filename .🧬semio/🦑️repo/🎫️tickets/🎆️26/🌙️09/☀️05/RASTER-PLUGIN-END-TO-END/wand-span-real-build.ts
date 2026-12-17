import {readFile,readdir} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import {source,code} from "./stage-wand-span-receipts";
const generated=join(import.meta.dir,"\u{1f5d1}\uFE0Fgenerated"),deps=join(generated,"wasm-clipboard-runtime-deps");
const base="\u270F\uFE0Fs/\u{1f50c}\uFE0Fplugins/\u{1f5a8}\uFE0Fraster/\u{1f5ff}\uFE0Fartifacts/\u{1f5a8}\uFE0Fraster/\u{1f3c5}\uFE0Fstandards/\u{1f516}\uFE0F1/\u{1fa86}\uFE0Fsubsets/\u2733\uFE0Fany/\u270F\uFE0Feditor/\u{1f3ae}\uFE0Fcommands";
const manifest=join(base,"\u{1f4e6}\uFE0Fpackages/\u{1f980}\uFE0Frust/Cargo.toml"),rootPath=join(base,"\u{1f980}\uFE0F.rs"),selectionPath=resolve(base,"\u{1f3af}\uFE0Fselect-pixels/\u{1f980}\uFE0F.rs");
const abs=(text:string,dir:string)=>text.replace(/#\[path\s*=\s*"([^"]+)"\]/g,(_,p)=>"#[path = "+JSON.stringify(resolve(dir,p))+"]");
let selection=abs(await readFile(selectionPath,"utf8"),dirname(selectionPath));let needle="#[path = "+JSON.stringify(resolve(source))+"]\nmod coverage;";
if(selection.split(needle).length!==2)throw Error("coverage anchor changed");selection=selection.replace(needle,"mod coverage {\n"+abs(code,dirname(source))+"\n"+(await readFile(join(import.meta.dir,"wand-span-real-effect.rs"),"utf8")).replace(/^\/\/!.*\n/,"")+"\n}\npub fn run_real_effect_probe(){coverage::real_effect_probe();}");
let root=abs(await readFile(rootPath,"utf8"),base);needle="#[path = "+JSON.stringify(selectionPath)+"]\n    pub mod select_pixels;";
if(root.split(needle).length!==2)throw Error("selection anchor changed");root=root.replace(needle,"pub mod select_pixels {\n"+selection+"\n}");
const section=(await readFile(manifest,"utf8")).split("[dependencies]")[1]!.split("[dev-dependencies]")[0]!,names=Array.from(section.matchAll(/^([\w-]+)\s*=/gm),m=>m[1]!.replaceAll("-","_"));
names.push("semio_framework_trace");
const files=await readdir(deps),args=names.flatMap(name=>{const f=files.filter(x=>x.startsWith("lib"+name+"-")&&(x.endsWith(".rmeta")||x.endsWith(".dylib")));if(f.length!==1)throw Error("missing or ambiguous "+name+": "+f);return["--extern",name+"="+join(deps,f[0]!)];});
const rustc="/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc",r=Bun.spawnSync([rustc,"--edition=2021","--crate-type=lib","--crate-name","semio_s_artifact_raster_raster_editor_commands","--target=wasm32-wasip2","--emit=link","-Adead_code","-Awarnings","-L","dependency="+deps,...args,"-o",join(generated,"libwand-span-real-commands.rlib"),"-"],{stdin:Buffer.from(root),stdout:"ignore",stderr:"pipe",env:{...process.env,CARGO_MANIFEST_DIR:resolve(dirname(manifest)),CARGO_PKG_VERSION:"0.1.0"}});if(r.exitCode!==0)throw Error(r.stderr.toString());console.log("staged span writer and real effect fixture wasm metadata passed");

const main="#[global_allocator] static HEAP:semio_framework_trace::HeapWitness=semio_framework_trace::HeapWitness;fn main(){semio_s_artifact_raster_raster_editor_commands::commands::select_pixels::run_real_effect_probe();}";
const executable=join(generated,"wand-span-real-effect.wasm");
const link=Bun.spawnSync([rustc,"--edition=2021","--target=wasm32-wasip2","-L","dependency="+deps,"--extern","semio_s_artifact_raster_raster_editor_commands="+join(generated,"libwand-span-real-commands.rlib"),...args.filter((_,i)=>Math.floor(i/2)===names.indexOf("semio_framework_trace")),"--extern","semio_framework_trace="+join(deps,files.find(x=>x.startsWith("libsemio_framework_trace-")&&x.endsWith(".rlib"))!),"-o",executable,"-"],{stdin:Buffer.from(main),stdout:"ignore",stderr:"pipe"});if(link.exitCode!==0)throw Error(link.stderr.toString());console.log("linked real effect Wasm");
