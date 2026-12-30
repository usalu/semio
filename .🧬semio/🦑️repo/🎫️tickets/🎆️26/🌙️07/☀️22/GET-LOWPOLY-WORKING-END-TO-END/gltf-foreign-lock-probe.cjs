// 📦️ Checks Cargo's foreign-path dev-dependency lock behavior using a tiny synthetic graph.
const fs = require('node:fs');const path = require('node:path');const cp = require('node:child_process');
const base = '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️22/GET-LOWPOLY-WORKING-END-TO-END/🗑️generated';
fs.mkdirSync(base,{recursive:true});const root=fs.mkdtempSync(path.join(base,'gltf-lock-probe-'));
function write(p,s){fs.mkdirSync(path.dirname(p),{recursive:true});fs.writeFileSync(p,s)}
function pkg(dir,name,extra=''){write(path.join(root,dir,'Cargo.toml'),`[package]\nname = "${name}"\nversion = "0.1.0"\nedition = "2021"\n[lib]\npath = "lib.rs"\n${extra}`);write(path.join(root,dir,'lib.rs'),'');}
function run(manifest){const r=cp.spawnSync('repo',['tools','exec','cargo','--','generate-lockfile','--offline','--manifest-path',path.join(root,manifest)],{encoding:'utf8',env:{...process.env,SEMIO_HOST_CAPACITY:'off',SEMIO_LANGUAGE:'en'}});if(r.status!==0)throw Error(r.stderr||r.stdout);}
function row(text,name){return text.split('[[package]]').find(block=>block.includes('name = "'+name+'"'))||''}
try{
 write(path.join(root,'foreign','Cargo.toml'),'[workspace]\nresolver = "2"\nmembers = ["snapshot", "draco", "dev-helper"]\n');
 pkg('foreign/draco','probe-draco','[dev-dependencies]\nprobe-dev-helper = { path = "../dev-helper" }\n');pkg('foreign/dev-helper','probe-dev-helper');
 pkg('foreign/snapshot','probe-snapshot','[dependencies]\nprobe-draco = { path = "../draco" }\n[dev-dependencies]\nprobe-dev-helper = { path = "../dev-helper" }\n');
 pkg('consumer','probe-consumer','[workspace]\n[dependencies]\nprobe-snapshot = { path = "../foreign/snapshot" }\n');
 run('foreign/Cargo.toml');run('consumer/Cargo.toml');
 const owner=fs.readFileSync(path.join(root,'foreign/Cargo.lock'),'utf8'),consumer=fs.readFileSync(path.join(root,'consumer/Cargo.lock'),'utf8');
 const source=row(owner,'probe-snapshot'),outside=row(consumer,'probe-snapshot'),dracoOwner=row(owner,'probe-draco'),dracoConsumer=row(consumer,'probe-draco');
 if(!source.includes('probe-draco')||!source.includes('probe-dev-helper')||!outside.includes('probe-draco')||outside.includes('probe-dev-helper')||!dracoOwner.includes('probe-dev-helper')||dracoConsumer.includes('probe-dev-helper')||consumer.includes('name = "probe-dev-helper"'))throw Error('Cargo foreign dev-dependency behavior differs');
 if(dracoConsumer.trim()!=='name = "probe-draco"\nversion = "0.1.0"')throw Error('Cargo foreign Draco row is not the exact name/version-only shape');
 console.log('Cargo confirms: workspace lock includes normal + dev edges; foreign consumer includes normal Draco edge only; Draco dev edges are omitted.');
}finally{fs.rmSync(root,{recursive:true,force:true})}
