import{readFileSync}from"node:fs";
const L=(f:string)=>JSON.parse(readFileSync(f,"utf8")) as{entry:string;size:Record<string,number>;edges:Record<string,string[]>};
const clo=(g:ReturnType<typeof L>,s:string[])=>{const seen=new Set(s),st=[...s];while(st.length){const a=st.pop()!;for(const n of g.edges[a]??[])if(!seen.has(n)){seen.add(n);st.push(n);}}return seen;};
const door=L(process.argv[2]!),kern=L(process.argv[3]!);
const sz=(s:Set<string>)=>{let t=0;for(const p of s)t+=(door.size[p]??kern.size[p]??0);return t;};
const k=clo(kern,[kern.entry]);console.log("kernel",k.size,sz(k));
const startsWith=(g:ReturnType<typeof L>,m:string)=>Object.keys(g.size).filter(p=>p.includes(m));
const seeds=process.argv.slice(4).flatMap(m=>startsWith(door,m));
const dc=clo(door,seeds);const extra=new Set([...dc].filter(p=>!k.has(p)));console.log("seeds",seeds.length,"closure",dc.size,sz(dc),"extra beyond kernel",extra.size,sz(extra));
