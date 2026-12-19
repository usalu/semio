import{readFileSync}from"node:fs";
const{entry,size,edges}=JSON.parse(readFileSync(process.argv[2]!,"utf8")) as{entry:string;size:Record<string,number>;edges:Record<string,string[]>};
const from=process.argv[3]??entry,top=Number(process.argv[4]??40);
const reach=(skip?:[string,string])=>{const seen=new Set([entry]),stack=[entry];while(stack.length){const a=stack.pop()!;for(const n of edges[a]??[]){if(skip&&skip[0]===a&&skip[1]===n)continue;if(!seen.has(n)){seen.add(n);stack.push(n);}}}return seen;};
const all=reach(),sum=(s:Set<string>)=>[...s].reduce((x,p)=>x+size[p]!,0);
console.log("total",all.size,sum(all));
const rows:any[]=[];
for(const a of all)if(a.includes(from))for(const n of new Set(edges[a]??[])){const kept=reach([a,n]);let lost=0,c=0;for(const p of all)if(!kept.has(p)){lost+=size[p]!;c++;}if(lost>0)rows.push({lost,c,a:a.split("/").slice(-4).join("/"),n:n.split("/").slice(-4).join("/")});}
rows.sort((x,y)=>y.lost-x.lost);for(const r of rows.slice(0,top))console.log(String(r.lost).padStart(9),String(r.c).padStart(5),r.a,"->",r.n);
