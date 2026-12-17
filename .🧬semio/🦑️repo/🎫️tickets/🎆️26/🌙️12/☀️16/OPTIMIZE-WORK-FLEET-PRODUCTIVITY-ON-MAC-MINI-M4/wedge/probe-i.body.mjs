const l=join(home,".local","share","semio","launcher","bin","repo");
const t=Date.now(),r=spawnSync(l,["--version"],{encoding:"utf8",timeout:10000,cwd:"/"});
const f=join(entry,"..","..","..","..","..");
const st=readFileSync(join(entry,"state.json"),"utf8").slice(0,120);
return {v:(r.stdout||r.stderr||"").slice(-110),ms:Date.now()-t,st};
