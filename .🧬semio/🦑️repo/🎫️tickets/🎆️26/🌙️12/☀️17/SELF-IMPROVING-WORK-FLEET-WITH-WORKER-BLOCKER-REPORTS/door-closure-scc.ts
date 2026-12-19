import{readFileSync}from"node:fs";
const{entry,size,edges}=JSON.parse(readFileSync(process.argv[2]!,"utf8")) as{entry:string;size:Record<string,number>;edges:Record<string,string[]>};
const short=(p:string)=>p.split("/").slice(-4).join("/");
let idx=0;const index=new Map<string,number>(),low=new Map<string,number>(),on=new Set<string>(),stack:string[]=[],comps:string[][]=[];
const it:{v:string;i:number}[]=[];
const start=(v:string)=>{index.set(v,idx);low.set(v,idx);idx++;stack.push(v);on.add(v);it.push({v,i:0});};
start(entry);
while(it.length){const f=it[it.length-1]!;const out=edges[f.v]??[];if(f.i<out.length){const w=out[f.i++]!;if(!(w in size))continue;if(!index.has(w))start(w);else if(on.has(w))low.set(f.v,Math.min(low.get(f.v)!,index.get(w)!));}
 else{if(low.get(f.v)===index.get(f.v)){const c:string[]=[];let w;do{w=stack.pop()!;on.delete(w);c.push(w);}while(w!==f.v);comps.push(c);}it.pop();if(it.length){const p=it[it.length-1]!.v;low.set(p,Math.min(low.get(p)!,low.get(f.v)!));}}}
comps.sort((a,b)=>b.length-a.length);
for(const c of comps.slice(0,5))console.log(c.length,c.reduce((s,p)=>s+size[p]!,0));
const big=new Set(comps[0]);
console.log("members sample by dir");const d=new Map<string,number>();for(const p of big){const k=p.split("/").slice(-5,-2).join("/");d.set(k,(d.get(k)??0)+size[p]!);}
for(const[k,v]of[...d].sort((a,b)=>b[1]-a[1]).slice(0,40))console.log(String(v).padStart(9),k);
