import{readFileSync}from"node:fs";
const{entry,size,edges}=JSON.parse(readFileSync(process.argv[2]!,"utf8")) as{entry:string;size:Record<string,number>;edges:Record<string,string[]>};
const short=(p:string)=>p.split("/").slice(-5).join("/");
const removed=new Set<string>();
const reach=(skip?:string)=>{const seen=new Set([entry]),st=[entry];while(st.length){const a=st.pop()!;for(const n of edges[a]??[]){if(removed.has(n)||n===skip)continue;if(!seen.has(n)){seen.add(n);st.push(n);}}}return seen;};
const sum=(s:Set<string>)=>{let x=0;for(const p of s)x+=size[p]!;return x;};
const rounds=Number(process.argv[3]??30);
let all=reach();console.log("start",all.size,sum(all));
for(let i=0;i<rounds;i++){let best:any;for(const n of all){if(n===entry)continue;const k=reach(n);let lost=0;for(const p of all)if(!k.has(p))lost+=size[p]!;if(!best||lost>best.lost)best={n,lost};}
 removed.add(best.n);all=reach();console.log(i,best.lost,"->",sum(all),all.size,short(best.n));}
