const l=join(home,".local","share","semio","launcher","bin","repo"),txt=readFileSync(l).toString("latin1"),mm=txt.match(/\.cache\/b\/[a-z]\/m\/bun\/([0-9a-f]{64})\/bun/);
const seed=mm?join(wt,mm[0]):null,cache=join(home,"Library","Caches","semio","runtimes","bun");
let dirs=[];try{dirs=readdirSync(cache).map(d=>d.slice(0,6)+(existsSync(join(cache,d,"bun"))?"B":"")+(existsSync(join(cache,d,".toolchain.json"))?"R":""));}catch(e){dirs=["noCache"];}
return {seed:mm?mm[0].slice(0,24)+"/"+mm[1].slice(0,6):null,seedOk:seed?existsSync(seed):null,cache:dirs,launcherBytes:statSync(l).size,hasFallback:txt.includes("runtimes")};
