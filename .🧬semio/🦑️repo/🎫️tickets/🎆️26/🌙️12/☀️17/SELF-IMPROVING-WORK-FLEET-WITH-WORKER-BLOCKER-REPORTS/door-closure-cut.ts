import{readFileSync}from"node:fs";
const{entry,size,edges}=JSON.parse(readFileSync(process.argv[2]!,"utf8")) as{entry:string;size:Record<string,number>;edges:Record<string,string[]>};
const short=(p:string)=>p.split("/").slice(-4).join("/");
const sets=process.argv.slice(3).map(s=>{const[a,b]=s.split("=>");return{a:a!,b:b!};});
const cut=(x:string,y:string)=>sets.some(s=>(s.a==="*"||x.includes(s.a))&&(s.b==="*"||y.includes(s.b)));
const seen=new Set([entry]),st=[entry];while(st.length){const a=st.pop()!;for(const n of edges[a]??[]){if(cut(a,n))continue;if(!seen.has(n)){seen.add(n);st.push(n);}}}
let t=0;for(const p of seen)t+=size[p]!;console.log("files",seen.size,"bytes",t);
const top=[...seen].sort((a,b)=>size[b]!-size[a]!).slice(0,0);
