const fs=require('fs'),cp=require('child_process'),path=require('path');
const ticket='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/',gen=ticket+'🗑️generated/',lane=gen+'n1/debug/build/a/';
function walk(d){return fs.readdirSync(d,{withFileTypes:true}).flatMap(x=>x.isDirectory()?walk(path.join(d,x.name)):[path.join(d,x.name)])}
const files=walk(lane),dirs=[...new Set(files.filter(p=>p.endsWith('.rmeta')||p.endsWith('.dylib')).map(path.dirname))];
const libs=[['semio_framework_value','af166ff9919b9912'],['semio_framework_value_persistent','c594e6ca0be25a54'],['semio_framework_hash','b961b75b44180b75']].map(([n,h])=>[n,files.find(p=>p.endsWith('/lib'+n+'-'+h+'.rmeta'))]);
if(libs.some(x=>!x[1]))throw Error('missing exact native metadata '+JSON.stringify(libs));
const read=p=>fs.readFileSync(p,'utf8').replace(/^\/\/!.*\n/,'');
const source='extern crate self as semio_os_kernel;pub mod channel{pub mod archive_ingress{pub mod blob_page{'+read(gen+'blob-page-verifier.rs')+'pub mod session{'+read(gen+'blob-page-ingress.rs')+'}}}}mod gate{'+read(ticket+'archive-blob-gate.rs')+'}';
const args=['--edition=2021','--crate-type=lib','--emit=metadata','--crate-name=archive_blob_gate_check','-o',gen+'archive-blob-gate-check.rmeta','-',...dirs.map(p=>'-Ldependency='+p),...libs.flatMap(([n,p])=>['--extern',n+'='+p])];
const r=cp.spawnSync('/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc',args,{input:source,encoding:'utf8'});console.log(r.stderr);if(!r.status)console.log('gate compiled with actual staged verifier, ingress and retained native metadata');process.exit(r.status??1);
