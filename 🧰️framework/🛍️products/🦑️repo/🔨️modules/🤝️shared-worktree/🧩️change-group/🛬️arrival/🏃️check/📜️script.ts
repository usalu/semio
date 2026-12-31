/** 📜️ One costly question of the arrival pass in a process of its own, so that it can be ended: `{root, path, content}` asks the tool check of the file with that content over live (`{findings}`), `{root, path, head, put, published, milliseconds}` which exports of the head are gone and which files on disk import them from the path (`{importers, complete}`). Exit code 2 when it could not tell.
 * @see ../../🧰️tool-check/🏃️run/🟦️.ts `runToolCheckV1` */
import {readFileSync} from "node:fs";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {typescriptFactsV1} from "../../../🧩️missing-half/🔌️adapters/🟦️.ts";
import {resolveReferenceV1} from "../../../🧩️missing-half/🟦️.ts";

/** 📤️ The exports of a script head that the arriving text no longer offers; none when that cannot be told. */
export function arrivalGoneNamesV1(path:string,head:string,put:string):readonly string[]{
 const now=typescriptFactsV1.exports(path,put);
 if(now.open||now.stars.length>0)return [];
 return typescriptFactsV1.exports(path,head).names.filter(name=>name!=="default"&&!now.names.includes(name));
}

const READS=128;

/** 🔎️ Who imports each name from `path`: the files of git's index and the script paths the journals name, so that files git does not track yet count, read from disk, the nearest to `path` first, until `milliseconds` are over (`complete` false) or the signal aborts; `barrels` is filled with the files that re-export `path` whole. */
export async function arrivalImportersV1(root:string,path:string,names:readonly string[],published:readonly string[],milliseconds:number,options:Readonly<{barrels?:Set<string>;signal?:AbortSignal}>={}):Promise<Readonly<{importers:Readonly<Record<string,readonly string[]>>;complete:boolean}>>{
 const end=Date.now()+milliseconds,found:Record<string,string[]>=Object.fromEntries(names.map(name=>[name,[]]));
 const forms=(base:string):readonly string[]=>[base,`${base}.ts`,`${base}.tsx`,`${base}.js`,`${base}/index.ts`,`${base}/🟦️.ts`,...base.endsWith(".js")?[`${base.slice(0,-3)}.ts`]:[]];
 const listed=Bun.spawnSync(["git","--no-optional-locks","-c","core.fsmonitor=false","-C",root,"ls-files","-z","--","*.ts","*.tsx","*.mts","*.js","*.mjs"],{env:Object.fromEntries(Object.entries(process.env).filter(([name])=>!name.startsWith("GIT_"))) as Record<string,string>,timeout:Math.max(1,milliseconds)});
 if(listed.exitedDueToTimeout)return{importers:found,complete:false};
 const shared=(file:string):number=>{let at=0;while(at<file.length&&file[at]===path[at])at++;return at;};
 const files=[...new Set([...published,...listed.exitCode===0?listed.stdout.toString("utf8").split("\0"):[]])].filter(file=>file!==""&&file!==path).map(file=>[file,shared(file)] as const).sort((left,right)=>right[1]-left[1]);
 for(let at=0;at<files.length;at+=READS){
  options.signal?.throwIfAborted();
  if(Date.now()>end)return{importers:found,complete:false};
  const texts=await Promise.all(files.slice(at,at+READS).map(async([file])=>[file,await readFile(join(root,file),"utf8").catch(()=>"")] as const));
  for(const[file,text]of texts){
   if(options.barrels!==undefined&&/\bexport\s*\*/u.test(text)&&typescriptFactsV1.exports(file,text).stars.some(star=>{const base=star.startsWith(".")?resolveReferenceV1(file,star):undefined;return base!==undefined&&forms(base).includes(path);}))options.barrels.add(file);
   const wanted=names.filter(name=>text.includes(name));
   if(wanted.length===0)continue;
   for(const row of typescriptFactsV1.imports(file,text)){
    const base=row.specifier.startsWith(".")?resolveReferenceV1(file,row.specifier):undefined;
    if(base!==undefined&&forms(base).includes(path))for(const name of wanted)if(row.names.includes(name)&&!found[name]!.includes(file))found[name]!.push(file);
   }
  }
 }
 return{importers:found,complete:true};
}

if(import.meta.main)try{
 const{root,path,content,head,put,published,milliseconds}=await new Response(Bun.stdin.stream()).json() as {root:string;path:string;content?:string;head?:string;put?:string;published?:string[];milliseconds?:number};
 if(head!==undefined){
  const names=arrivalGoneNamesV1(path,Buffer.from(head,"base64").toString("utf8"),Buffer.from(put!,"base64").toString("utf8"));
  console.log(JSON.stringify(names.length===0?{importers:{},complete:true}:await arrivalImportersV1(root,path,names,published??[],milliseconds??20_000)));
 }
 else{
  const{toolViewV1}=await import("../../🧰️tool-check/🔌️builder/🟦️.ts"),{runToolCheckV1}=await import("../../🧰️tool-check/🏃️run/🟦️.ts");
  const live=toolViewV1(root),bytes=Buffer.from(content!,"base64");
  const{findings}=await runToolCheckV1({root,language:"en",members:[path],view:{read:other=>other===path?bytes:live.read(other)}});
  console.log(JSON.stringify({findings:findings.map(row=>`${row.kind} ${row.path}${row.target===null?"":` -> ${row.target}`}`)}));
 }
}catch(error){
 console.error(String((error as Error)?.message??error));
 process.exitCode=2;
}
