import {readFile,readdir} from "node:fs/promises";
import {join} from "node:path";
import {createHash} from "node:crypto";
const source="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/📸️checkpoint/👣️cursor/🦀️.rs",generated=join(import.meta.dir,"🗑️generated"),deps=join(generated,"checkpoint-wasm-deps");
let code=await readFile(source,"utf8");if(createHash("sha256").update(code).digest("hex")!=="bb0ead59387e2fb14f28e43cda4477715ade0625d62c91fbe9f54361c2156d38")throw Error("unwitnessed checkpoint source");
const anchor=" /// 🔎️ Borrows only the exact initialized checkpoint prefix";if(code.split(anchor).length!==2)throw Error("prefix insertion anchor");code=code.replace(anchor,(await readFile(join(import.meta.dir,"checkpoint-prefix-method.rs"),"utf8"))+anchor);
code=code.replace(/^\/\/!.*\n/,"")+"\n"+await readFile(join(import.meta.dir,"checkpoint-prefix-real.rs"),"utf8");
const files=await readdir(deps),args=["semio_framework_value","semio_framework_pixels"].flatMap(name=>[".rmeta",".rlib"].flatMap(ext=>{const f=files.filter(x=>x.startsWith("lib"+name+"-")&&x.endsWith(ext));if(f.length!==1)throw Error("missing/ambiguous "+name+": "+f);return["--extern",name+"="+join(deps,f[0]!)];}));
const r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc","--edition=2021","--target=wasm32-wasip2","-Awarnings","-L","dependency="+deps,...args,"-o",join(generated,"checkpoint-prefix.wasm"),"-"],{stdin:Buffer.from(code),stdout:"ignore",stderr:"pipe"});if(r.exitCode!==0)throw Error(r.stderr.toString());console.log("checkpoint prefix Wasm linked");
