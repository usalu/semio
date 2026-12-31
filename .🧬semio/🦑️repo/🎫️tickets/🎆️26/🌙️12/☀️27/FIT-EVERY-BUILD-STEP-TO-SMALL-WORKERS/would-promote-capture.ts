/** 🧪️ Runs inside a linked copy of live with a stage over it: the promoter of that copy captures and stages each asked entry into a private store, publishes no pointer, and the verdict goes into a file. Started by `would-promote.py`; see there. */
import {createHash} from "node:crypto";
import {readFileSync,writeFileSync} from "node:fs";
import {join} from "node:path";

const [mirror,store,verdictFile,askFile]=process.argv.slice(2) as [string,string,string,string];
const ask=JSON.parse(readFileSync(askFile,"utf8")) as{stage:Record<string,string>;manifests:Record<string,string[]>;through:Record<string,string[]>};
const build=join(mirror,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"),authorizers=join(mirror,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers");
const verdict:{state:"ok"|"refused"|"doubt";entries:{entry:string;files:number;lacking:string[]}[];covered:number;why:string;rows:{entry:string;path:string;message:string}[]}={state:"doubt",entries:[],covered:0,why:"the capture did not finish",rows:[]};
const save=():void=>writeFileSync(verdictFile,JSON.stringify(verdict));
save();
try{
 const{promoteLiveTreeV1}=await import(join(build,"🏛️sealed/🔁️promoter/🟦️.ts"));
 const{partitionEntryKeysV1}=await import(join(build,"🏛️sealed/📍️establish/🟦️.ts"));
 const{createNxAuthorizerReadSessionV1,NX_AUTHORIZER_GENERATION_MAXIMUM_BYTES_V1}=await import(join(authorizers,"🔒️read-session/🟦️.ts"));
 const{door,kernels}=partitionEntryKeysV1() as{door:string;kernels:string[]};
 const holds=(entry:string):Set<string>|undefined=>ask.manifests[entry]===undefined?undefined:new Set(ask.manifests[entry]);
 const open=new Set(Object.keys(ask.through)),chosen:string[]=[];
 const covers=(entry:string,path:string):boolean=>ask.through[path]!.some(held=>holds(entry)?.has(held));
 for(const entry of [door,...kernels])if(holds(entry)===undefined)chosen.push(entry);
 if([...open].some(path=>covers(door,path)))chosen.push(door);
 if(chosen.includes(door))for(const path of [...open])if(covers(door,path))open.delete(path);
 while(open.size>0){
  const best=kernels.map(entry=>({entry,hit:[...open].filter(path=>covers(entry,path))})).sort((a,b)=>b.hit.length-a.hit.length)[0];
  if(best===undefined||best.hit.length===0)break;
  chosen.push(best.entry);for(const path of best.hit)open.delete(path);
 }
 const also=process.env.WOULD_PROMOTE_KERNEL;
 if(also!==undefined&&also!==""){const named=kernels.filter(entry=>entry.split("/").slice(0,-1).join("/").endsWith(also));if(named.length!==1)throw Error(`no single kernel is named ${also}`);chosen.push(named[0]!);}
 if(!chosen.some(entry=>kernels.includes(entry)))chosen.push(kernels.map(entry=>({entry,count:ask.manifests[entry]?.length??0})).sort((a,b)=>b.count-a.count)[0]!.entry);
 const session=createNxAuthorizerReadSessionV1(NX_AUTHORIZER_GENERATION_MAXIMUM_BYTES_V1),seen=new Set<string>();
 const trouble=/EPERM|EACCES|ENOMEM|ENOSPC|EMFILE|EROFS|[Nn]o-follow|linked|bounded original regular source|did not load within|was not loaded|busy|cancel/u;
 for(const entry of [...new Set(chosen)]){
  const name=entry.split("/").slice(-3).join("/");
  process.stderr.write(`[would-promote] capturing ${name}\n`);
  try{
   const result=await promoteLiveTreeV1(mirror,entry,process.env,(text:string)=>{process.stderr.write(text);},undefined,{stage:true,isolatedStore:store,generation:session});
   if(result.status!=="staged"){verdict.why=`the promoter answered "${result.status}" for ${name}, not "staged"`;save();process.exit(0);}
   const files=(JSON.parse(result.text) as{files:{path:string;sha256:string}[]}).files;
   for(const file of files){const wanted=ask.stage[file.path];if(wanted===undefined)continue;if(wanted!==file.sha256){verdict.why=`the capture read another text than the stage's for ${file.path}`;save();process.exit(0);}seen.add(file.path);}
   const captured=new Set(files.map(file=>file.path));
   verdict.entries.push({entry:name,files:files.length,lacking:(ask.manifests[entry]??[]).filter(path=>!captured.has(path)&&ask.stage[path]!=="deleted")});
  }catch(error){
   const failure=error as{code?:string;message?:string;rows?:readonly{path:string;line:number;column:number;message:string;detail?:string}[]};
   const rows=(failure.rows??[]).map(row=>({entry:name,path:row.path,message:row.detail??row.message}));
   const absent=rows.flatMap(row=>[...row.message.matchAll(/ENOENT[^']*'([^']+)'/gu)].map(match=>match[1]!)).filter(path=>path.startsWith(mirror+"/")).map(path=>path.slice(mirror.length+1));
   const mine=absent.filter(path=>{try{readFileSync(join("/Users/ueli/Documents/semio",path));return ask.stage[path]!=="deleted";}catch{return false;}});
   if(failure.code!=="SEMIO_IMPLEMENTATION_NONE"||rows.length===0){verdict.why=`the capture of ${name} failed outside the promoter's refusal: ${failure.message??String(error)}`;save();process.exit(0);}
   if(mine.length>0){verdict.why=`the copy lacks ${mine[0]}, which live has`;save();process.exit(0);}
   if(rows.some(row=>trouble.test(row.message))){verdict.why=`the capture of ${name} met trouble of its own: ${rows.find(row=>trouble.test(row.message))!.message}`;save();process.exit(0);}
   verdict.rows.push(...rows);
   break;
  }
 }
 verdict.covered=seen.size;
 verdict.state=verdict.rows.length>0?"refused":"ok";
 verdict.why="";
}catch(error){verdict.why=(error as Error).message;}
save();
