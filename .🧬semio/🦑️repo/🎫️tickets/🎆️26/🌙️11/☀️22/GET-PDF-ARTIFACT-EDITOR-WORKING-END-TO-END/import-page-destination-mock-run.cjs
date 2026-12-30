const cp=require("node:child_process"),path=require("node:path"),fs=require("node:fs"),root=__dirname,dir=path.join(root,"🗑️generated","page-destination-proof");
fs.mkdirSync(dir,{recursive:true});const exe=path.join(dir,process.platform==="win32"?"proof.exe":"proof"),test=path.join(root,"import-page-destination-mock-test.rs");
const compile=cp.spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition=2021","--test",test,"-o",exe],{stdio:"inherit"});if(compile.status!==0)process.exit(compile.status??1);const run=cp.spawnSync(exe,[],{stdio:"inherit"});process.exit(run.status??1);
