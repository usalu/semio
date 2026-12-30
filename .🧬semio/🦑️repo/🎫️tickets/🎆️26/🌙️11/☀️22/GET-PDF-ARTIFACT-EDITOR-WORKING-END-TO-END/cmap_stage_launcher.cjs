const {spawnSync}=require('node:child_process');
const path=require('node:path');
const dir=__dirname;
const out=path.join(dir,'🗑️generated',process.platform==='win32'?'cmap-stage-test.exe':'cmap-stage-test');
let r=spawnSync('rustc',['--edition=2021','--test',path.join(dir,'cmap_stage_test.rs'),'-o',out],{stdio:'inherit'});
if(r.status!==0)process.exit(r.status??1);
r=spawnSync(out,[],{stdio:'inherit'});
process.exit(r.status??1);
