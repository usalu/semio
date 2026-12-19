import{readFileSync}from"node:fs";
const{entry,size,edges}=JSON.parse(readFileSync(process.argv[2]!,"utf8")) as{entry:string;size:Record<string,number>;edges:Record<string,string[]>};
const short=(p:string)=>p.split("/").slice(-4).join("/");
const target=Object.keys(size).find(p=>p.endsWith(process.argv[3]!))!;
const rev:Record<string,string[]>={};for(const[a,o]of Object.entries(edges))for(const n of o)(rev[n]??=[]).push(a);
const tainted=new Set([target]),st=[target];while(st.length){const x=st.pop()!;for(const a of rev[x]??[])if(!tainted.has(a)){tainted.add(a);st.push(a);}}
console.log("tainted",tainted.size,"untainted",Object.keys(size).length-tainted.size);
let ub=0;for(const p of Object.keys(size))if(!tainted.has(p))ub+=size[p]!;console.log("untainted bytes",ub);
const heads=new Map<string,string[]>();
for(const a of Object.keys(size))if(!tainted.has(a))for(const n of edges[a]??[])if(tainted.has(n))(heads.get(n)??heads.set(n,[]).get(n)!).push(a);
console.log("gate heads",heads.size);
for(const[h,from]of heads)console.log(String(size[h]).padStart(7),short(h),"<-",from.slice(0,3).map(short).join(" | "));
