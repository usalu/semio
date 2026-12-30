const fs=require("node:fs"),path=require("node:path"),cp=require("node:child_process");
const area=path.join(__dirname,"🗑️generated"), source=fs.readFileSync(process.argv[2],"utf8");
const first=source.indexOf("pub fn text_pointer"),end=source.indexOf("/// ⌨️ Moves the caret",first);
if(first<0||end<=first)throw Error("Text pointer source does not match");
const sources=[["red",fs.readFileSync(path.join(area,"text-pointer-original.rs"),"utf8")],["green",source.slice(first,end)]];
const model=fs.readFileSync(path.join(__dirname,"text-pointer-native.rs"),"utf8");
for(const [mode,source] of sources){
  const stem=path.join(area,"text-pointer-"+mode),script=stem+".rs";
  fs.writeFileSync(script,model+"\n"+source,{flag:"wx"});
  const build=cp.spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition=2021","--test","-Awarnings",script,"-o",stem],{stdio:"inherit"});
  if(build.status!==0)throw Error("Compile: "+mode);
  const witness=cp.spawnSync(stem,[],{encoding:"utf8"});
  process.stdout.write(mode+"\n"+witness.stdout);
  if(mode==="red" ? witness.status!==101 || !witness.stdout.includes("1 passed; 3 failed") : witness.status!==0)throw Error("Unexpected native result: "+mode);
}
