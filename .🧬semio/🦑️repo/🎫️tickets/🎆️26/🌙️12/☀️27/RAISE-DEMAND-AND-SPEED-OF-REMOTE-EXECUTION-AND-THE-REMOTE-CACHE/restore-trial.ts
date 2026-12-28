/** 🧪️ Tries the return of set-aside cache entries on a scratch server: copies come in while it runs, are served, and leave again. Usage: bun restore-trial.ts <scratch folder>. Reads the set-aside index and the content store, writes only below the scratch folder. */
import {constants,copyFileSync,existsSync,mkdirSync,readFileSync,readdirSync,rmSync} from "node:fs";
import {dirname,join} from "node:path";
import {homedir} from "node:os";
import {startRemoteCacheServerV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🖥️server/🟦️.ts";
const scratch=process.argv[2];if(!scratch?.startsWith("/private/tmp/claude-501/"))throw Error("scratch folder required");
const from=join(homedir(),".local/share/semio/lost-cache-index-2026-12-27/p-stranded-1798364360294/fleet/cache-server/v1"),blobs=join(homedir(),".cache/semio/cas/v1/o"),to=join(scratch,"store","v1");
const copy=(source:string,target:string)=>{mkdirSync(dirname(target),{recursive:true});copyFileSync(source,target,constants.COPYFILE_FICLONE|constants.COPYFILE_EXCL);};
const blob=(hash:string)=>join(blobs,hash.slice(0,2),hash.slice(2));
const complete:{name:string;refs:string[]}[]=[],broken:string[]=[];
for(const first of readdirSync(join(from,".meta/main/ac")))for(const file of readdirSync(join(from,".meta/main/ac",first))){
 if(complete.length>=60&&broken.length>=5)break;
 const name=first+"/"+file.slice(0,-5),refs=JSON.parse(readFileSync(join(from,".meta/main/ac",first,file),"utf8")).refs as string[];
 if(!refs?.length||!existsSync(join(from,"main/ac",name)))continue;
 if(refs.every(hash=>existsSync(blob(hash)))){if(complete.length<60)complete.push({name,refs});}
 else if(broken.length<5&&refs.some(hash=>!existsSync(blob(hash))&&!existsSync(blob(hash)+".z")))broken.push(name);
}
const server=await startRemoteCacheServerV1({directory:join(scratch,"store"),host:"127.0.0.1",port:0,maximumBytes:2**31,maximumEntryBytes:2**30,maximumAgeDays:30,defaultInstance:"main",tokens:{}});
const ask=async(name:string)=>(await fetch(`${server.url.replace(/\/$/u,"")}/main/ac/${name.split("/")[1]}`)).status,count=async(names:string[])=>{const all:Record<string,number>={};for(const name of names){const status=await ask(name);all[status]=(all[status]??0)+1;}return all;};
const names=complete.map(row=>row.name);
try{
 console.log("sample",names.length,"complete,",broken.length,"with missing files; root exists",existsSync(to));
 console.log("before",await count(names));
 for(const {name,refs} of complete){for(const hash of new Set(refs))if(!existsSync(join(to,"main/cas",hash.slice(0,2),hash)))copy(blob(hash),join(to,"main/cas",hash.slice(0,2),hash));copy(join(from,"main/ac",name),join(to,"main/ac",name));copy(join(from,".meta/main/ac",name+".json"),join(to,".meta/main/ac",name+".json"));}
 for(const name of broken){copy(join(from,"main/ac",name),join(to,"main/ac",name));copy(join(from,".meta/main/ac",name+".json"),join(to,".meta/main/ac",name+".json"));}
 const start=performance.now();await server.store.refresh();
 console.log("pass",Math.round(performance.now()-start),"ms; added while running",await count(names),"; with missing files",await count(broken));
 for(const name of names){rmSync(join(to,"main/ac",name),{force:true});rmSync(join(to,".meta/main/ac",name+".json"),{force:true});}
 await server.store.refresh();console.log("taken out again",await count(names));
}finally{await server.stop();}
