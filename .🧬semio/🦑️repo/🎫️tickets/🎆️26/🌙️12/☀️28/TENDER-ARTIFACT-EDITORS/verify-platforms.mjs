import {spawn} from "node:child_process";
import {fileURLToPath} from "node:url";
import {join, parse} from "node:path";
import {mkdir} from "node:fs/promises";
const ticket=fileURLToPath(new URL(".",import.meta.url));
const root=fileURLToPath(new URL("../../../../../../../",import.meta.url));
const plugin=join(root,"✏️s","🔌️plugins","📑️tender");
const targets=["x86_64-pc-windows-msvc","x86_64-unknown-linux-gnu"];
const targetDir=join(ticket,"🗑️generated","platform");
await mkdir(targetDir,{recursive:true});
for(const target of targets)for(const name of ["tendering","gaeb","onorm","sia","hub"]){
  const manifest=name==="hub"?join(root,"🌎️hub","Cargo.toml"):join(plugin,"🗿️artifacts",name,"📦️packages","🦀️rust","Cargo.toml");
  const args=["check","--locked","-Zbuild-std=std,panic_abort","--target",target,"--manifest-path",manifest,"--tests","-j4"];
  if(name==="hub")args.push("-p","semio-hub-tender-component");
  const child=spawn("cargo",args,{cwd:parse(root).root,stdio:"inherit",env:{...process.env,CARGO_TARGET_DIR:targetDir,CARGO_PROFILE_DEV_DEBUG:"0"}});
  const code=await new Promise((resolve,reject)=>{child.on("exit",resolve);child.on("error",reject)});
  if(code!==0)throw Error([name,target,code].join(" "));
  console.log("Checked",target,name);
}
