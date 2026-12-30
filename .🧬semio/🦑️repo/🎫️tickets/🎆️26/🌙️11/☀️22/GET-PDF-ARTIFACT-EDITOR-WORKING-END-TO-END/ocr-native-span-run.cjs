const cp=require("node:child_process"),path=require("node:path"),d=path.join(__dirname,"🗑️generated","ocr-native-fixture"),exe=path.join(d,process.platform==="win32"?"candidate-test.exe":"candidate-test");
const compile=cp.spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition=2021","--test",path.join(d,"candidate.rs"),"-o",exe],{stdio:"inherit"});if(compile.status!==0)process.exit(compile.status??1);
const result=cp.spawnSync(exe,[],{stdio:"inherit"});process.exit(result.status??1);
