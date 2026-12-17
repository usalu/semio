import {readFile,readdir,mkdir,symlink,stat,readlink} from "node:fs/promises";
import {basename,dirname,join,resolve} from "node:path";
import {build} from "./aligned-checkpoint-bundle";
const base="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command",manifest=join(base,"📦️packages/🦀️rust/Cargo.toml"),deps=join(import.meta.dir,"🗑️generated/aligned-release-deps"),generated=join(import.meta.dir,"🗑️generated");
await mkdir(deps,{recursive:true});
for(const root of [".cache/b/r/m/u/l/p35e9b/wasm32-wasip2/release/build",".cache/b/r/m/u/l/p35e9b/release/build"]){
 for await(const name of new Bun.Glob("**/out/*").scan({cwd:root,onlyFiles:true})){
  if(!/\.(rmeta|rlib|dylib)$/.test(name))continue;
  const from=resolve(root,name),to=join(deps,basename(name));try{await symlink(from,to)}catch(e:any){if(e.code!=="EEXIST")throw e}
 }
}
const absolute=(text:string,dir:string)=>text.replace(/#\[path\s*=\s*"([^"]+)"\]/g,(_,p)=>"#[path = "+JSON.stringify(resolve(dir,p))+"]");
const b=await build();let root=absolute(await readFile(join(base,"🦀️.rs"),"utf8"),base);
for(const [path,name,visibility] of [[join(base,"🧵️retained-command-job/🦀️.rs"),"retained_command_job",""],[join(base,"🏭️producer/🦀️.rs"),"producer","pub "]] as const){
 const anchor="#[path = "+JSON.stringify(resolve(path))+"]\n"+visibility+"mod "+name+";";
 if(root.split(anchor).length!==2)throw Error("anchor "+name);
 root=root.replace(anchor,visibility+"mod "+name+" {\n"+absolute(b.changed.get(path)!,dirname(path))+"\n}");
}
const section=(await readFile(manifest,"utf8")).split("[dependencies]")[1]!.split("[dev-dependencies]")[0]!,names=Array.from(section.matchAll(/^([\w-]+)\s*=/gm),m=>m[1]!.replaceAll("-","_")),files=await readdir(deps);
const args:string[]=[];for(const name of names){const crate=name==="replication"?"protocol":name;const f=files.filter(x=>x.startsWith("lib"+crate+"-")&&(x.endsWith(".rmeta")||x.endsWith(".dylib")));if(!f.length)throw Error("missing "+name);const ranked=(await Promise.all(f.map(async n=>({n,ms:(await stat(join(deps,n))).mtimeMs,target:await readlink(join(deps,n))})))).filter(x=>x.n.endsWith(".dylib")||x.target.includes("/wasm32-wasip2/"));if(!ranked.length)throw Error("missing wasm metadata "+name);ranked.sort((a,b)=>b.ms-a.ms);args.push("--extern",name+"="+join(deps,ranked[0]!.n))}
const rustc="/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc",r=Bun.spawnSync([rustc,"--edition=2021","--crate-type=lib","--crate-name","semio_plugin_retained_command","--target=wasm32-wasip2","--emit=metadata","-Adead_code","-Awarnings","-L","dependency="+deps,...args,"-o",join(generated,"libaligned-checkpoint.rmeta"),"-"],{stdin:Buffer.from(root),stdout:"ignore",stderr:"pipe",env:{...process.env,CARGO_MANIFEST_DIR:resolve(dirname(manifest)),CARGO_PKG_VERSION:"0.1.0"}});if(r.exitCode!==0)throw Error(r.stderr.toString());console.log("integrated aligned checkpoint producer/job metadata passed");
