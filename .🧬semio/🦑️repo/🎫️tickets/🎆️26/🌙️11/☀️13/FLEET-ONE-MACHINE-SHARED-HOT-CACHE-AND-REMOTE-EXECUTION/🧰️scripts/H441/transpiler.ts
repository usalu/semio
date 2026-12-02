import {readFileSync} from "node:fs";
const mode=process.argv[2]??"new",file=process.argv[3]!;
const source=readFileSync(file,"utf8");
const shared=new Bun.Transpiler({loader:"ts"});
const rss=()=>`${(process.memoryUsage().rss/1048576).toFixed(0)} MB`;
const foot=()=>{const out=Bun.spawnSync(["footprint","-p",String(process.pid)]).stdout.toString().match(/phys_footprint: (.*)/);return out?.[1]??"?";};
console.log(mode,"source",source.length,"bytes");
for(let round=0;round<10;round++){
 for(let index=0;index<300;index++){const t=mode==="new"?new Bun.Transpiler({loader:"ts"}):shared;t.scan(source+"\n//"+index+round).imports.length;}

 console.log(`round ${round} (${(round+1)*300} scans) rss ${rss()} footprint ${foot()}`);
}
