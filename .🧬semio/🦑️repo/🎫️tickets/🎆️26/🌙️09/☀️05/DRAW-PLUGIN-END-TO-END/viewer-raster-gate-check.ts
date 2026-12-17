import {resolve,join} from "node:path";
const dir=import.meta.dir,out=join(dir,"🗑️generated","viewer-raster-gate");await Bun.$`mkdir -p ${out}`.quiet();
const rustc=resolve(".cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"),exe=join(out,"test");
for(const cmd of [[rustc,"--edition=2021",join(dir,"raster-source-interface.rs"),"-o",exe],[exe]]){let r=Bun.spawnSync(cmd,{stdout:"inherit",stderr:"inherit"});if(r.exitCode)process.exit(r.exitCode)}
