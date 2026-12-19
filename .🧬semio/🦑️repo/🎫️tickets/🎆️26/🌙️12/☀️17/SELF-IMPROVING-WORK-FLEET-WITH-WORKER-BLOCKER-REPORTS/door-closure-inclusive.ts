import{readFileSync}from"node:fs";
const{entry,size,edges}=JSON.parse(readFileSync(process.argv[2]!,"utf8")) as{entry:string;size:Record<string,number>;edges:Record<string,string[]>};
const short=(p:string)=>p.split("/").slice(-4).join("/");
const clo=(s:string)=>{const seen=new Set([s]),st=[s];while(st.length){const a=st.pop()!;for(const n of edges[a]??[]){if(!seen.has(n)){seen.add(n);st.push(n);}}}return seen;};
const sum=(s:Set<string>)=>{let t=0;for(const p of s)t+=size[p]!;return t;};
for(const m of process.argv.slice(3)){for(const p of Object.keys(size))if(p.endsWith(m)){console.log("==",short(p));const rows=[...new Set(edges[p]!)].map(n=>({n,c:clo(n)})).map(r=>({n:r.n,files:r.c.size,b:sum(r.c)})).sort((a,b)=>b.b-a.b);for(const r of rows.slice(0,25))console.log(String(r.b).padStart(9),String(r.files).padStart(5),short(r.n));}}
