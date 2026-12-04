import {mkdtempSync,watch,writeFileSync,mkdirSync} from "node:fs";import {tmpdir} from "node:os";import {join} from "node:path";
const root=mkdtempSync(join(tmpdir(),"lat-"));mkdirSync(join(root,"src"));
for(const recursive of [false,true]){
 const dir=recursive?join(root,"src"):root;let got=0;const w=watch(dir,{recursive,persistent:false},()=>{if(!got)got=performance.now();});
 await new Promise(r=>setTimeout(r,300));const t=performance.now();writeFileSync(join(dir,"f"+recursive),"1");
 const end=t+30000;while(!got&&performance.now()<end)await new Promise(r=>setTimeout(r,20));
 console.log(recursive?"recursive":"shallow", got?Math.round(got-t)+" ms":"none in 30 s");w.close();}
