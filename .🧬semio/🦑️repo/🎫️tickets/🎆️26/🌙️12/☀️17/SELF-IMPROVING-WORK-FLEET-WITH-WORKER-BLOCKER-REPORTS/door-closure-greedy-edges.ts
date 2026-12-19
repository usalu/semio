import{readFileSync}from"node:fs";
const{entry,size,edges}=JSON.parse(readFileSync(process.argv[2]!,"utf8")) as{entry:string;size:Record<string,number>;edges:Record<string,string[]>};
const short=(p:string)=>p.split("/").slice(-4).join("/");
const owned=(p:string)=>/🚪️door\/|🏛️sealed\/(?!🧪️)|🏗️build\/📜️script\.ts|⌨️command\/🏃️invocation|📸️snapshot\/🚪️door|🚀️launch/u.test(p);
const cuts=new Set<string>();const key=(a:string,b:string)=>a+"\0"+b;
const reach=(extra?:string)=>{const seen=new Set([entry]),st=[entry];while(st.length){const a=st.pop()!;for(const n of edges[a]??[]){const k=key(a,n);if(cuts.has(k)||k===extra)continue;if(!seen.has(n)){seen.add(n);st.push(n);}}}return seen;};
const sum=(s:Set<string>)=>{let t=0;for(const p of s)t+=size[p]!;return t;};
let all=reach();console.log("start",all.size,sum(all));
for(let i=0;i<Number(process.argv[3]);i++){let best:any;const base=sum(all);
 for(const a of all)if(owned(a))for(const n of new Set(edges[a]??[])){const k=key(a,n);if(cuts.has(k))continue;const r=reach(k);const d=base-sum(r);if(!best||d>best.d)best={a,n,k,d};}
 if(!best||best.d<=0)break;cuts.add(best.k);all=reach();console.log(i,best.d,"->",sum(all),short(best.a),"=>",short(best.n));}
