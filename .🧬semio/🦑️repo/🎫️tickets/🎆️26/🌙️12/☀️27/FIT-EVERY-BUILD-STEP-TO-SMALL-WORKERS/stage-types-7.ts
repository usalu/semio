/** ⚖️ Checks the types of one stage with TypeScript 7.0.2 and reports only what live does not already have. Both sides use the same compiler, the same generated configuration (the staged module of `typecheck-native-stage`) and the same files: live as it stands (for a stage that is live already: `TYPES7_BASELINE`, a mirror of live with the texts from before the landing and without its new files), and a mirror of live with the stage's text over it. An error counts as new when its file, code and message occur more often in the stage than on live; line numbers are shown, not compared.
 * usage (from the repository root): bun stage-types-7.ts <tool mirror> <stage mirror> <file list> <files per part>
 * exit 0 no new error, 1 new errors, 2 the check itself failed. */
import {existsSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";

const [tool,mirror,list,size]=process.argv.slice(2) as [string,string,string,string],live=process.env.TYPES7_BASELINE??process.cwd(),files=readFileSync(list,"utf8").split("\n").filter(Boolean),per=Math.max(1,Number(size)||24);
type Row=Readonly<{file:string;line:number;column:number;code:string;message:string}>;
const side=await import(join(tool,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🟦️.ts"));
const booked=(async(_:unknown,body:(handle:{environment:Record<string,string>;preempted:undefined})=>Promise<unknown>)=>body({environment:{},preempted:undefined})) as never;
const here=process.cwd(),plain=(text:string)=>text.replaceAll(mirror+"/","").replaceAll(here+"/","").replaceAll(here,"").replaceAll(live+"/","").replaceAll(mirror,"").replaceAll(live,"");
async function check(root:string,part:readonly string[]):Promise<readonly Row[]>{
 const cache=mkdtempSync(join(tmpdir(),"types7-"));
 try{
  const options={...side.typecheckArgumentsV1(part),noImporters:true,allErrors:true};
  const result=await side.runTypecheckV1(root,{check:part,pairs:[]},options,"en",{cacheDirectory:cache,ensureCompiler:async()=>{},compile:(request:object)=>side.typecheckCompileV1({...request,capacity:booked})});
  if(!(result.files>=part.length))throw new Error(`only ${result.files} of ${part.length} files were judged`);
  return result.diagnostics.map((row:Row)=>({...row,file:plain(row.file),message:plain(row.message)}));
 }finally{rmSync(cache,{recursive:true,force:true});}
}
const key=(row:Row)=>row.file+"\n"+row.code+"\n"+row.message,count=(rows:readonly Row[])=>{const seen=new Map<string,number>();for(const row of rows)seen.set(key(row),(seen.get(key(row))??0)+1);return seen;};
const news=new Map<string,Row>(),old=new Map<string,Row>(),fixed=new Set<string>();let liveErrors=0,stageErrors=0;
try{
 for(let from=0;from<files.length;from+=per){
  const part=files.slice(from,from+per),known=part.filter(file=>existsSync(join(live,file))),started=Date.now();
  const before=known.length===0?[]:await check(live,known),after=await check(mirror,part),had=count(before),has=count(after);
  liveErrors+=before.length;stageErrors+=after.length;
  for(const row of after){const left=had.get(key(row))??0;if(left>0){had.set(key(row),left-1);old.set(key(row)+"\n"+row.line+":"+row.column,row);}else news.set(key(row)+"\n"+row.line+":"+row.column,row);}
  for(const row of before)if((has.get(key(row))??0)===0)fixed.add(key(row));
  console.log(`part ${from/per+1} of ${Math.ceil(files.length/per)}: ${part.length} files (${part.length-known.length} new), live ${before.length} errors, stage ${after.length}, ${Math.round((Date.now()-started)/1000)} s`);
 }
}catch(error){console.log("THE CHECK ITSELF FAILED: "+String((error as Error)?.stack??error).slice(0,1500));process.exit(2);}
for(const row of old.values())console.log(`ALSO ON LIVE ${row.file}:${row.line}:${row.column} ${row.code} ${row.message}`);
for(const row of news.values())console.log(`NEW ${row.file}:${row.line}:${row.column} ${row.code} ${row.message}`);
console.log(`VERDICT ${news.size===0?"no new error":news.size+" NEW ERRORS"}: ${files.length} files, TypeScript 7.0.2, live ${liveErrors}, stage ${stageErrors} (counted per part), ${fixed.size} gone`);
process.exit(news.size===0?0:1);
