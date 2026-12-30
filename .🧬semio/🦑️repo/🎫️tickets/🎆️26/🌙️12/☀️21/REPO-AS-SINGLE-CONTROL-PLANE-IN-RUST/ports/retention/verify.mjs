import{createRequire}from"node:module";
import{existsSync,lstatSync,readFileSync,realpathSync}from"node:fs";
import{join,resolve}from"node:path";
/** 🔗️ Reads only: whether every link the consumer record names resolves, and every direct dependency of each of the four scopes. */
const root=resolve(import.meta.dirname,"../../../../../../../../.."),record=JSON.parse(readFileSync(join(root,".cache/b/d/m/consumer/3f08bbea4d32f0217cbc.consumer.json"),"utf8"));
let links=0,broken=0;for(const row of record.rows)for(const link of row.links){links++;if(!existsSync(join(root,link)))broken++;}
console.log(`consumer links ${links}, broken ${broken}`);
for(const scope of["♻️mit-bestand","🌎️hub","🎓️teaching","🏢️semio-tech"]){
 const lock=JSON.parse(readFileSync(join(root,scope,"bun.lock"),"utf8").replace(/("(?:[^"\\]|\\.)*")|,(?=\s*[}\]])/gu,(_,quoted)=>quoted??""));
 let total=0,packages=0;const failed=[];
 for(const[member,value]of Object.entries(lock.workspaces)){
  const from=join(root,scope,member),require=createRequire(join(from,"package.json"));
  for(const name of Object.keys({...value.dependencies,...value.devDependencies})){
   total++;
   try{require.resolve(name);continue;}catch{}
   try{require.resolve(name+"/package.json");packages++;continue;}catch{}
   let found=false;for(let at=from;;at=resolve(at,"..")){if(existsSync(join(at,"node_modules",name,"package.json"))){found=true;break;}if(at===resolve(at,".."))break;}
   if(found)packages++;else failed.push(`${member||"."}:${name}`);
  }
 }
 console.log(`${scope}: ${total} direct dependencies, ${total-packages-failed.length} resolved by require.resolve, ${packages} only as an installed package (no require entry), ${failed.length} missing ${failed.slice(0,6).join(", ")}`);
}
