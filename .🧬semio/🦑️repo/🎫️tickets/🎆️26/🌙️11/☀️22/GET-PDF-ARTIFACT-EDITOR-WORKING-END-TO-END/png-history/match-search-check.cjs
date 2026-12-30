const a=require('node:assert/strict'),p=require('node:path'),{spawnSync}=require('node:child_process');
const root=__dirname,src=p.join(root,'match-search-tests.rs'),out=p.join(root,'..','🗑️generated',process.platform==='win32'?'png-match-search.exe':'png-match-search');
const rust=spawnSync('rustup',['run','nightly-2026-07-20','rustc','--edition=2021','--test','--crate-name','png_match_search',src,'-o',out],{stdio:'inherit'});
a.equal(rust.status,0);
a.equal(spawnSync(out,[],{stdio:'inherit'}).status,0);
