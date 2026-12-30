import {appendFileSync,lstatSync,readFileSync,readdirSync,rmSync,rmdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
const R="/Users/ueli/Documents/semio",T=import.meta.dir,L=R+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library",root=R+"/.cache/b/r/m/u";
const SINCE=1797990300000,ANCHOR=/^semio_framework_value(_read)?$/;
const tier=process.argv[2],apply=process.argv[3]==="--apply";
if(tier!=="variant"&&tier!=="superseded")throw Error("usage: unit-store-prune.ts variant|superseded [--apply]");
const sup=await import(L+"/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🪢️supersession/🟦️.ts"),spool=await import(L+"/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📏️spool-size/🟦️.ts"),holders=await import(L+"/🏗️build/🗄️cas/🫂️holders/🟦️.ts"),cas=await import(L+"/🏗️build/🗄️cas/🗃️store/🟦️.ts"),reclaim=await import(L+"/🏗️build/🗄️cas/🪦️reclaim/🟦️.ts");
const hex=(key:string)=>key.slice(key.lastIndexOf("/")+1);
const rows:any[]=await sup.scanUnitDeclarationsV1(root);
const meta=new Map<string,any>(rows.map(row=>[hex(row.key),JSON.parse(readFileSync(join(row.directory,row.newest),"utf8"))]));
const depsOf=(key:string):string[]=>meta.get(key)?.retention?.units??[];
const current=new Set<string>();
const keep=(key:string)=>{const todo=[key];while(todo.length){const next=todo.pop()!;if(current.has(next))continue;current.add(next);todo.push(...depsOf(next));}};
for(const file of readdirSync(root+"/x"))if(/^p[0-9a-f]+\.jsonl$/.test(file))for(const line of readFileSync(root+"/x/"+file,"utf8").split("\n")){if(!line)continue;const event=JSON.parse(line);if(event.atMs>=SINCE&&event.key&&["hit","publish","miss","remote-hit"].includes(event.kind))keep(event.key);}
for(const row of rows)if(row.storedAt>=SINCE)keep(hex(row.key));
const memo=new Map<string,string|null>();
const oldAnchor=(key:string):string|null=>{if(memo.has(key))return memo.get(key)!;memo.set(key,null);let found:string|null=null;if(!current.has(key)){const entry=meta.get(key);if(entry&&ANCHOR.test(entry.crate))found=key;else for(const next of depsOf(key)){found=oldAnchor(next);if(found)break;}}memo.set(key,found);return found;};
const crates=new Set([...current].map(key=>meta.get(key)?.crate));
const why=(key:string):string|null=>{if(current.has(key))return null;const anchor=oldAnchor(key);if(anchor)return "built against "+meta.get(anchor).crate+" "+anchor+", which no run since 02:45 used";return tier==="superseded"&&crates.has(meta.get(key)?.crate)?"a unit of this crate is current, this one was not used since 02:45":null;};
const gone=rows.filter(row=>why(hex(row.key))!==null),goneKeys=new Set(gone.map(row=>row.key)),live=new Set<string>();
for(const row of rows)if(!goneKeys.has(row.key))for(const hash of row.refs)live.add(hash);
const only=new Set<string>();for(const row of gone)for(const hash of row.refs)if(!live.has(hash))only.add(hash);
const store=cas.createCasStoreV1();
let bytes=0;for(const hash of only){try{const info=lstatSync(store.objectPath(hash));if(holders.casLinksBeyondKeepersV1(info.nlink,()=>holders.casKeeperCountSyncV1(store.root,store.policy,hash))<=1)bytes+=info.blocks*512;}catch{}}
writeFileSync(join(T,"🗑️generated","twinJ-prune-"+tier+".jsonl"),gone.map(row=>JSON.stringify({key:hex(row.key),crate:meta.get(hex(row.key)).crate,storedAt:new Date(row.storedAt).toISOString(),why:why(hex(row.key))})).join("\n")+"\n");
console.log(JSON.stringify({tier,apply,entries:gone.length,objects:only.size,diskMiB:Math.round(bytes/1048576)}));
if(apply){
 for(const row of gone){for(const name of row.files)rmSync(join(row.directory,name),{force:true});try{rmdirSync(row.directory);}catch{}}
 spool.dropSpooledJobsV1(root,new Set(gone.map(row=>hex(row.key))));
 holders.resetCasHeldCacheV1();
 const result=await reclaim.reclaimCasObjectsV1(store,only);
 appendFileSync(join(T,"🗑️generated","twinJ-prune-applied.jsonl"),JSON.stringify({atMs:Date.now(),tier,entries:gone.length,...result})+"\n");
 console.log(JSON.stringify(result));
}
