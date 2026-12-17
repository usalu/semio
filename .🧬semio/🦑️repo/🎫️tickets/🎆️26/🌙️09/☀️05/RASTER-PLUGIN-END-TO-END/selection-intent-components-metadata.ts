import assert from "node:assert/strict";
import {mkdir,readFile,symlink,link,rm} from "node:fs/promises";
import {basename,dirname,join,resolve} from "node:path";
import {buildIntent} from "./selection-intent-owner-bundle.ts";
const generated=join(import.meta.dir,"🗑️generated"),dependencies=join(generated,"intent-owner-meta-deps"),output=join(generated,"intent-owner-components.rmeta");
const bundle=await buildIntent(true),components=[...bundle.green.keys()].find(path=>path.includes("🏪️stores/📥️staging/🧱️components/🦀️.rs"));assert(components);
const capture=await Bun.file(join(generated,"raster-selection-prefix-release-capture.json")).json(),receiptText=await Bun.file(capture.receipt.path).text(),digest=(text:string)=>new Bun.CryptoHasher("sha256").update(text).digest("hex");assert.equal(digest(receiptText),capture.receipt.sha256,"receipt digest");const receipt=JSON.parse(receiptText),candidates=new Map<string,Set<string>>();
await mkdir(dependencies);
try{
 for(const unit of receipt.units){const name=unit.message.target.name;for(const artifact of unit.artifacts??[]){const path=receipt.strings[artifact.path],valid=path.replaceAll("\\","/").includes("/wasm32-wasip2/")&&path.endsWith(".rmeta")||unit.message.target.kind.includes("proc-macro")&&/\.(dylib|so|dll)$/.test(path);if(!valid||!(await Bun.file(path).exists()))continue;const paths=candidates.get(name)??new Set<string>();paths.add(path);candidates.set(name,paths);const destination=join(dependencies,basename(path));try{await symlink(path,destination,"file")}catch(error){if((error as NodeJS.ErrnoException).code==="EEXIST")continue;await link(path,destination)}}}
 const root=dirname(dirname(dirname(components))),manifest=join(root,"📦️packages/🦀️rust/Cargo.toml"),text=await readFile(manifest,"utf8"),section=text.split("[dependencies]")[1]!.split("[dev-dependencies]")[0]!,names=Array.from(section.matchAll(/^([\w-]+)\s*=/gm),match=>match[1]!.replaceAll("-","_")),args:string[]=[];
 for(const name of names){const resolved=[...candidates.get(name)??[]];assert.equal(resolved.length,1,"dependency "+name);args.push("--extern",name+"="+join(dependencies,basename(resolved[0]!)));}
 const absolute=(text:string,dir:string)=>text.replace(/#\[path\s*=\s*"([^"]+)"\]/g,(_,path)=>"#[path = "+JSON.stringify(resolve(dir,path))+"]");
 const rootText=absolute(await readFile(join(root,"🦀️.rs"),"utf8"),root),anchor="#[path = "+JSON.stringify(resolve(components))+"]\npub mod stores_components;";assert.equal(rootText.split(anchor).length,2,"crate root anchor");
 const source=rootText.replace(anchor,"pub mod stores_components {\n"+absolute(bundle.green.get(components)!,dirname(components))+"\n}");
 const proc=Bun.spawn(["repo","tools","exec","--light","rustc","--","--edition=2021","--crate-type=lib","--crate-name","semio_plugin_instance_stores","--target=wasm32-wasip2","--emit=metadata","-L","dependency="+dependencies,...args,"-o",output,"-"],{stdin:"pipe",stdout:"pipe",stderr:"pipe",env:{...Bun.env,CARGO_MANIFEST_DIR:resolve(dirname(manifest)),CARGO_PKG_VERSION:"0.1.0"}});
 proc.stdin.write(source);await proc.stdin.end();const [stdout,stderr,exit]=await Promise.all([new Response(proc.stdout).text(),new Response(proc.stderr).text(),proc.exited]);if(stdout)console.log(stdout);assert.equal(exit,0,stderr);console.log("actual instance-stores Wasm metadata passed",digest(bundle.green.get(components)!));
}finally{await rm(dependencies,{recursive:true,force:true});await rm(output,{force:true});}
