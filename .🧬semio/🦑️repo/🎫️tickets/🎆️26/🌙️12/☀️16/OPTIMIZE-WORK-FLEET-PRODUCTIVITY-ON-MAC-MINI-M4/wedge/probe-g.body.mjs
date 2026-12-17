const r=spawnSync("/bin/cat",[join(wt,".gitignore")],{encoding:"utf8",timeout:8000});
const l=join(home,".local","share","semio","launcher","bin","repo");
return {bv:manifest.bootVersion,cat:(r.stderr||"ok").slice(0,50),lsz:statSync(l).size,wt:wt.replace(home,"~")};
