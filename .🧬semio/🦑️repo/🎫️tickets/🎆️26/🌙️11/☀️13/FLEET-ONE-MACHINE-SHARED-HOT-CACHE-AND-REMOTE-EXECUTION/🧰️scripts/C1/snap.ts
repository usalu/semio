import {appendFileSync} from "node:fs";
import {heapSize} from "bun:jsc";
export const summarize=(label:string,log:string):void=>{
 const s=(Bun as any).generateHeapSnapshot() as {nodes:number[];nodeClassNames:string[]};const by=new Map<string,[number,number]>();
 for(let at=0;at<s.nodes.length;at+=4){const name=s.nodeClassNames[s.nodes[at+2]!]!;const row=by.get(name)??[0,0];row[0]++;row[1]+=s.nodes[at+1]!;by.set(name,row);}
 const top=[...by].sort((a,b)=>b[1][1]-a[1][1]).slice(0,14).map(([name,[count,size]])=>({name,count,mb:Math.round(size/1048576*10)/10}));
 appendFileSync(log,JSON.stringify({label,heapMB:Math.round(heapSize()/1048576),top})+"\n");
};
