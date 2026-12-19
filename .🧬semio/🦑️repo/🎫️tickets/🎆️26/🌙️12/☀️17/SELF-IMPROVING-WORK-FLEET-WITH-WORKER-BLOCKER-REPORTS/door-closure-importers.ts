import{readFileSync}from"node:fs";
const{entry,size,edges}=JSON.parse(readFileSync(process.argv[2]!,"utf8")) as{entry:string;size:Record<string,number>;edges:Record<string,string[]>};
const short=(p:string)=>p.split("/").slice(-5).join("/");
const rev:Record<string,string[]>={};for(const[a,o]of Object.entries(edges))for(const n of o)(rev[n]??=[]).push(a);
for(const m of process.argv.slice(3)){for(const p of Object.keys(size))if(p.endsWith(m)){console.log("==",short(p),size[p]);console.log(" importers:");for(const a of rev[p]??[])console.log("   <-",short(a));console.log(" imports:");for(const n of edges[p]??[])console.log("   ->",short(n),size[n]);}}
