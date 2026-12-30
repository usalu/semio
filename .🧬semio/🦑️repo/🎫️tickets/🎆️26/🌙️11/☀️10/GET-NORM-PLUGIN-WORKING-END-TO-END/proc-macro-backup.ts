/** 🧳️ Copies the unit cache entries that hold a host library, out of the store (their other inputs are libraries that a rebuild reproduces byte for byte, so the keys come out the same) (`backup`), and puts them back under the same keys (`restore`, a dry run without `--apply`; `--replace` also outdates an entry that now holds other bytes; `--root=` names another store, with `SEMIO_CAS_ROOT` for its objects).
 * @see ./proc-macro-identity-2026-12-23.md */
import {copyFileSync,existsSync,mkdirSync,readFileSync,readdirSync,statSync} from "node:fs";
import {join,resolve} from "node:path";

const repo=resolve(import.meta.dirname,"../../../../../../.."),library=join(repo,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"),root=process.argv.find(argument=>argument.startsWith("--root="))?.slice(7)??join(repo,".cache/b/r/m/u"),out=join(import.meta.dirname,"🗑️generated/proc-macro-backup");
const units=await import(join(library,"⚡️caching/🦀️cargo/🗃️unit-cache/💾️store/🟦️.ts")),cas=await import(join(library,"🏗️build/🗄️cas/🗃️store/🟦️.ts")),sync=await import(join(library,"🏗️build/🗄️cas/🗃️store/🔁️sync/🟦️.ts"));
const casRoot=cas.casRootV1(),hasLibrary=(entry:any)=>entry.outputs.some((output:any)=>/\.(dylib|so|dll)$/u.test(output.name));
const digests=(entry:any):string[]=>[...new Set<string>([...entry.outputs.map((output:any)=>output.sha256),entry.stdout,entry.stderr].filter((sha:unknown)=>typeof sha==="string"))];
const entries=units.storePathsV1(root).entries,[mode]=process.argv.slice(2),apply=process.argv.includes("--apply"),replace=process.argv.includes("--replace");

if(mode==="backup"){
 const wanted:string[]=[];
 for(const shard of readdirSync(entries))for(const key of readdirSync(join(entries,shard))){const entry=units.newestEntryV1(root,key);if(entry&&hasLibrary(entry))wanted.push(key);}
 const sizes={entries:0,objects:0,missingObjects:0},objects=new Set<string>();
 mkdirSync(join(out,"o"),{recursive:true});
 for(const key of wanted){
  const entry=units.newestEntryV1(root,key)!;
  const from=join(entries,key.slice(0,2),key),to=join(out,"e",key);mkdirSync(to,{recursive:true});
  for(const file of readdirSync(from).filter(name=>name.endsWith(".json"))){copyFileSync(join(from,file),join(to,file));sizes.entries+=statSync(join(to,file)).size;}
  for(const sha of digests(entry)){
   if(objects.has(sha))continue;
   const bytes=sync.readCasObjectSyncV1(casRoot,sha)??units.readSpillObjectV1(root,sha);if(bytes===undefined){sizes.missingObjects++;continue;}
   await Bun.write(join(out,"o",sha),bytes);objects.add(sha);sizes.objects+=bytes.length;
  }
 }
 console.log(JSON.stringify({units:wanted.length,objects:objects.size,entryBytes:sizes.entries,objectBytes:sizes.objects,missingObjects:sizes.missingObjects}));
}else if(mode==="restore"){
 const count:Record<string,number>={};
 for(const key of readdirSync(join(out,"e"))){
  const file=readdirSync(join(out,"e",key)).sort().at(-1)!,entry=JSON.parse(readFileSync(join(out,"e",key,file),"utf8")),held=units.newestEntryV1(root,key);
  const present=(sha:string)=>sync.hasCasObjectSyncV1(casRoot,sha)||units.readSpillObjectV1(root,sha)!==undefined;
  const same=held!==undefined&&JSON.stringify(held.outputs.map((output:any)=>output.sha256))===JSON.stringify(entry.outputs.map((output:any)=>output.sha256));
  const state=held===undefined?"missing":!same?"other-bytes":digests(held).every(present)?"present":"objects-missing";
  count[state]=(count[state]??0)+1;
  if(state!=="present")console.log(state,entry.crate,key.slice(0,8));
  if(!apply||state==="present"||state==="other-bytes"&&!replace)continue;
  if(!digests(entry).every(sha=>existsSync(join(out,"o",sha)))){count.incomplete=(count.incomplete??0)+1;continue;}
  for(const sha of digests(entry))if(sync.putCasFileSyncV1(casRoot,join(out,"o",sha)).hash!==sha)throw Error("backup object differs from its name: "+sha);
  units.writeEntryV1(root,state==="other-bytes"?{...entry,createdMs:Date.now()}:entry);
  count.restored=(count.restored??0)+1;
 }
 console.log(JSON.stringify({apply,replace,...count}));
}else throw Error("usage: proc-macro-backup.ts backup | restore [--apply] [--replace] [--root=<store>]");
