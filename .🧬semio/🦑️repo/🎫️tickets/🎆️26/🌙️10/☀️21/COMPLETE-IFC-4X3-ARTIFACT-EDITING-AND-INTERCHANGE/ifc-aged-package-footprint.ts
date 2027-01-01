/** 📦 Measures unique aged build bytes before any temporary package retirement. */
import {join,resolve} from "node:path";
import {lstat,readdir} from "node:fs/promises";
const root=resolve(import.meta.dirname,"🗑️generated"),minAge=Date.now()-3*3600_000;
const extension=/^(?:index[.]html|app[.]js|edition-worker[.]js|ifc-chunk-[a-zA-Z0-9]+[.]js|[.]ifc-poc[.]json|sw[.]js|wall[.]ifc)$/u;
const packageName=/^(?:r|poc-r)[0-9]+(?:-[a-z0-9-]+)?$/u;
const sourceOwners=(await readdir(import.meta.dirname,{withFileTypes:true})).filter(row=>row.isFile()&&/\.(?:ts|mjs|py|json|sh)$/u.test(row.name));
const references=new Set<string>();
for(const file of sourceOwners){
 const content=await Bun.file(join(import.meta.dirname,file.name)).text();
 for(const match of content.matchAll(/🗑️generated[/\\]((?:r|poc-r)[0-9]+(?:-[a-z0-9-]+)?)(?![a-z0-9-])/gu))references.add(match[1]!);
}
const groups=new Map<string,{bytes:number;present:number;oldRaw:number;oldAuth:number}>();
let all=0,raw=0,auth=0,referenced=0;
for(const entry of await readdir(root,{withFileTypes:true})){
 if(!entry.isDirectory()||!packageName.test(entry.name))continue;
 const dir=join(root,entry.name),files=await readdir(dir,{withFileTypes:true});
 if(!files.some(row=>row.name==="index.html"))continue;
 const held=references.has(entry.name)||(await lstat(join(dir,"index.html"))).mtimeMs>minAge;
 const authenticated=files.some(row=>row.name===".ifc-poc.json");
 all++;
 if(held)referenced++;else if(authenticated)auth++;else raw++;
 for(const file of files){
  if(!file.isFile()||!extension.test(file.name))continue;
  const bytes=await Bun.file(join(dir,file.name)).bytes(),pin=new Bun.CryptoHasher("sha256").update(bytes).digest("hex");
  const group=groups.get(pin)??{bytes:bytes.length,present:0,oldRaw:0,oldAuth:0};
  if(held)group.present++;else if(authenticated)group.oldAuth++;else group.oldRaw++;
  groups.set(pin,group);
 }
}
let rawExclusive=0,totalExclusive=0,retained=0,duplicate=0;
for(const group of groups.values()){
 if(!group.present&&!group.oldAuth)rawExclusive+=group.bytes;
 if(!group.present)totalExclusive+=group.bytes;
 else retained+=group.bytes;
 duplicate+=group.bytes*(group.present+group.oldRaw+group.oldAuth-1);
}
console.log(JSON.stringify({all,raw,auth,referenced,rawExclusive,totalExclusive,retained,duplicate}));
