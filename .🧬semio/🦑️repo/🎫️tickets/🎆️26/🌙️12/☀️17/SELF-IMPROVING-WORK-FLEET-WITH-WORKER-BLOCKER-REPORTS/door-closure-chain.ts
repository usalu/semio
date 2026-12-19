import{readFileSync}from"node:fs";
const{entry,size,edges}=JSON.parse(readFileSync(process.argv[2]!,"utf8")) as{entry:string;size:Record<string,number>;edges:Record<string,string[]>};
const m=process.argv[3]!;const prev=new Map<string,string>([[entry,""]]),q=[entry];while(q.length){const a=q.shift()!;for(const n of edges[a]??[])if(!prev.has(n)){prev.set(n,a);q.push(n);}}
const t=[...prev.keys()].find(p=>p.includes(m));if(!t)console.log("none");else{const o:string[]=[];for(let a:string|undefined=t;a;a=prev.get(a)||undefined)o.push(a.split("/").slice(-4).join("/"));console.log(o.reverse().join("\n -> "));}
