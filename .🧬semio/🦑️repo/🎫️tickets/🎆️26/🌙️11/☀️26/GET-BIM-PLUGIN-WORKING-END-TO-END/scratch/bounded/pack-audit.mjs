import{readdirSync,readFileSync,statSync,openSync,readSync,closeSync}from"node:fs";import{join}from"node:path";
const dir=process.argv[2],out={packs:0,valid:0,bad:[],records:0,scopes:new Set(),formats:new Set(),sequences:[]};
for(const name of readdirSync(dir).filter(n=>n.endsWith(".pack"))){out.packs++;const path=join(dir,name),size=statSync(path).size,fd=openSync(path,"r"),buf=Buffer.alloc(Math.min(size,1<<20));readSync(fd,buf,0,buf.length,0);closeSync(fd);
 const nl=buf.indexOf(10);if(nl<0){out.bad.push([name,"no-newline"]);continue;}
 let h;try{h=JSON.parse(buf.subarray(0,nl).toString())}catch(e){out.bad.push([name,"json"]);continue;}
 const sum=h.records.reduce((t,r)=>t+r.bytes,0);out.scopes.add(h.scope.slice(0,8));out.formats.add(h.format.slice(0,12));
 if(nl+1+sum!==size){out.bad.push([name,"size",size,nl+1+sum]);continue;}out.valid++;out.records+=h.records.length;out.sequences.push(h.sequence);}
console.log(JSON.stringify({...out,scopes:[...out.scopes],formats:[...out.formats],sequences:out.sequences.sort((a,b)=>a-b).slice(-5)}));
