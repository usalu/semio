import { readFile, readdir } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";

const generated=join(import.meta.dir,"🗑️generated"), deps=join(generated,"clipboard-rust-metadata","deps");
const base="✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands";
const manifest=join(base,"📦️packages/🦀️rust/Cargo.toml"), rootPath=join(base,"🦀️.rs"), selectionPath=resolve(base,"🎯️select-pixels/🦀️.rs");
const absolute=(text:string,dir:string)=>text.replace(/#\[path\s*=\s*"([^"]+)"\]/g,(_,p)=>`#[path = ${JSON.stringify(resolve(dir,p))}]`);
let root=absolute(await readFile(rootPath,"utf8"),base);
let selection=await readFile(join(generated,"wand-runtime-select.rs"),"utf8");
const anchor=`#[path = ${JSON.stringify(selectionPath)}]\n    pub mod select_pixels;`;
if(root.split(anchor).length!==2)throw new Error("selection module anchor changed");
root=root.replace(anchor,`pub mod select_pixels {\n${selection}\n}`);
let text=await readFile(manifest,"utf8"), section=text.split("[dependencies]")[1].split("[dev-dependencies]")[0], names=Array.from(section.matchAll(/^([\w-]+)\s*=/gm),m=>m[1].replaceAll("-","_"));
const files=await readdir(deps),args=names.flatMap(name=>{let f=files.filter(x=>x.startsWith(`lib${name}-`)&&(x.endsWith(".rmeta")||x.endsWith(".dylib")));if(f.length!==1)throw new Error(`missing/ambiguous ${name}: ${f}`);return ["--extern",`${name}=${join(deps,f[0])}`];});
const cmd=["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc","--edition=2021","--crate-type=lib","--crate-name","semio_s_artifact_raster_raster_editor_commands","--target=wasm32-wasip2","--emit=metadata","-Adead_code","-Awarnings","-L",`dependency=${deps}`,...args,"-o",join(generated,"libwand-runtime-commands.rmeta"),"-"];
const result=Bun.spawnSync(cmd,{stdin:Buffer.from(root),stdout:"ignore",stderr:"pipe",env:{...process.env,CARGO_MANIFEST_DIR:resolve(dirname(manifest)),CARGO_PKG_VERSION:"0.1.0",SEMIO_WAND_METRICS_RS:resolve(import.meta.dir,"wand-runtime-metrics.rs")}});
if(result.exitCode!==0)throw new Error(result.stderr.toString());
console.log("Real Raster commands plus Wand metrics wasm metadata passed");
