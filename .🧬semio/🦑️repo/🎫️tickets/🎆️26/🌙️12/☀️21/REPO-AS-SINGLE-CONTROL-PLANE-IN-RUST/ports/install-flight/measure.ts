import {createHash} from "node:crypto";
import {copyFileSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";

const repo=process.cwd(),scratch=mkdtempSync(join(process.env.MEASURE_DIRECTORY!,"m-"));
process.env.SEMIO_LAND_CACHE=join(scratch,"state");
const module=resolve(repo,"🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot");
const {captureCheckoutSnapshotV1,holdCheckoutSnapshotV1}=await import(join(module,"🟦️.ts"));
const {withCheckoutBuildRootV1}=await import(join(module,"🪞️build-root/🟦️.ts"));
const work=join(scratch,"w","🧰️framework"),top=join(scratch,"w"),signal=new AbortController().signal;
const put=(path:string,text:string)=>{const at=join(["Cargo.toml",".cargo/config.toml"].includes(path)?top:work,path);mkdirSync(dirname(at),{recursive:true});writeFileSync(at,text);};
const crate=(name:string,path:string,dependencies:string,target:string)=>put(name+"/package/Cargo.toml",`[package]\nname="${name}"\nversion="0.1.0"\nedition="2021"\n${target}\npath="../${path}"\n[dependencies]\n${dependencies}`);
put("Cargo.toml",'[workspace]\nresolver="2"\nmembers=["🧰️framework/base/package","🧰️framework/mid/package","🧰️framework/leaf/package"]\n');
put(".cargo/config.toml","[unstable]\nchecksum-freshness = true\n");
copyFileSync(join(repo,"rust-toolchain.toml"),join(top,"rust-toolchain.toml"));
crate("base","lib.rs","","[lib]");
crate("mid","lib.rs",'base={path="../../base/package"}\n',"[lib]");
crate("leaf","main.rs",'mid={path="../../mid/package"}\n','[[bin]]\nname="leaf"');
put("base/lib.rs","pub fn base()->u32{1}\n");
put("mid/lib.rs",'pub fn mid()->String{format!("{}{}",base::base(),include_str!("note.txt"))}\n');
put("mid/note.txt","alpha");
put("leaf/main.rs",'fn main(){println!("{} {}",mid::mid(),env!("STAMP"));}\n');
put("leaf/package/build.rs",'fn main(){println!("cargo:rerun-if-changed=../data");let mut names:Vec<String>=std::fs::read_dir("../data").unwrap().map(|e|e.unwrap().file_name().into_string().unwrap()).collect();names.sort();println!("cargo:rustc-env=STAMP={}",names.join("+"));}\n');
put("leaf/data/one","1");

const command=(args:string[],cwd:string,environment:Record<string,string>={})=>{
 const {RUSTC_WRAPPER:_wrapper,RUSTFLAGS:_flags,CARGO_TARGET_DIR:_target,...base}=process.env;
 const run=Bun.spawnSync(args,{cwd,env:{...base,CARGO_NET_OFFLINE:"true",...environment}});
 if(run.exitCode!==0)throw Error(args.join(" ")+"\n"+run.stderr.toString());
 return {out:run.stdout.toString(),err:run.stderr.toString()};
};
command(["cargo","generate-lockfile","--offline"],top);
const build=(root:string,target:string)=>{
 const {err}=command(["cargo","build","-v","--release","--offline","--locked"],root,{CARGO_TARGET_DIR:target});
 const binary=join(target,"release","leaf"+(process.platform==="win32"?".exe":""));
 if(process.env.MEASURE_REASONS)console.log(root.slice(-12),target.slice(-12),[...err.matchAll(/^\s*Dirty (.+)$/gmu)].map(match=>match[1]).join(" ; "));
 return {units:[...err.matchAll(/^\s*Compiling (\S+)/gmu)].map(match=>match[1]!),digest:createHash("sha256").update(readFileSync(binary)).digest("hex").slice(0,16),says:command([binary],scratch).out.trim()};
};
const edits:[string,()=>void][]=[
 ["first",()=>{}],
 ["no change",()=>{}],
 ["leaf change",()=>put("leaf/main.rs",'fn main(){println!("v2 {} {}",mid::mid(),env!("STAMP"));}\n')],
 ["base change, same size",()=>put("base/lib.rs","pub fn base()->u32{2}\n")],
 ["revert of base",()=>put("base/lib.rs","pub fn base()->u32{1}\n")],
 ["include_str input",()=>put("mid/note.txt","bravo")],
 ["file added to build.rs input",()=>put("leaf/data/two","2")],
 ["file removed from build.rs input",()=>rmSync(join(work,"leaf/data/two"))],
];
{const {checkoutSnapshotBaseV1}=await import(join(module,"🟦️.ts"));mkdirSync(join(checkoutSnapshotBaseV1(top),"000000000000"),{recursive:true});await holdCheckoutSnapshotV1(top,"000000000000");}
const lane=join(scratch,"lane"),old=join(scratch,"old-lane");
console.log("| change | new root per capture: units | build root: units | output | equals clean build of the build root |\n| --- | --- | --- | --- | --- |");
for(const [name,edit] of edits){
 edit();
 const capture=await captureCheckoutSnapshotV1({workspace:top,signal});
 const before=build(capture.root,old+"-"+capture.digest.slice(0,12)+"-"+name.replace(/\W/gu,""));
 await withCheckoutBuildRootV1(capture,{signal},async(built:{root:string},counts:{copied:number;removed:number;kept:number})=>{
  if(process.env.MEASURE_REASONS)console.log("counts",JSON.stringify(counts));
  const incremental=build(built.root,lane),clean=join(scratch,"clean");
  rmSync(clean,{recursive:true,force:true});
  const fresh=build(built.root,clean);
  console.log(`| ${name} | ${before.units.length} | ${incremental.units.length} ${incremental.units.join(",")} | ${incremental.says} | ${incremental.digest===fresh.digest?"yes "+fresh.digest:"NO "+incremental.digest+" / "+fresh.digest} |`);
 });
}
console.log("scratch "+scratch);
