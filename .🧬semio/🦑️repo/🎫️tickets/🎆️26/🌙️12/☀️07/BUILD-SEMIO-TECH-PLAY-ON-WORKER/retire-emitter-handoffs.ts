import {execFileSync} from "node:child_process";
import {lstatSync,readFileSync,readdirSync,statfsSync} from "node:fs";
import {basename,join,resolve} from "node:path";
import {pathToFileURL} from "node:url";

const root=process.cwd(),cutoff=Date.parse("2026-12-06T15:00:00Z"),mode=process.argv[2];
if(process.platform!=="darwin"||!["dry-run","retire"].includes(mode))throw Error("Darwin and explicit dry-run or retire required");
const load=(path:string)=>import(pathToFileURL(join(root,path)).href);
const routing=await load("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const publication=await load("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/📤️publication/🟦️.ts");
const cache=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts");
const manifestReader=await load("🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/📋️manifest/🟦️.ts");
const handoff=await load("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🤝️release-handoff/🟦️.ts");
const schema=JSON.parse(readFileSync(join(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🤝️release-handoff/🧬️schema/🔣️.json"),"utf8"));
const {validateJsonSchemaSubset}=await load("🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts");
const census=()=>{
 const output=execFileSync("/bin/ps",["-axo","pid=,lstart=,comm="],{encoding:"utf8"});
 const old=output.trim().split("\n").flatMap(line=>{const match=line.trim().match(/^(\d+)\s+(\w+\s+\w+\s+\d+\s+\d\d:\d\d:\d\d\s+\d{4})\s+(.+)$/);if(!match)throw Error("Unparseable process census");const started=Date.parse(match[2]!);if(!Number.isFinite(started))throw Error("Unparseable process start");const name=basename(match[3]!);return started<=cutoff&&/^(bun|node|repo|cargo|rustc)(?:$|[-.])/i.test(name)?[match[1]+" "+match[2]+" "+name]:[];});
 if(old.length)throw Error("Old runtime may own handoff: "+old.join("; "));
};
const space=(path:string)=>{const s=statfsSync(path);return s.bavail*s.bsize;};
const {createBuildBootstrapCapabilitiesV1}=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📤️child/🟦️.ts");
const capabilities=await createBuildBootstrapCapabilitiesV1(root,["cache","gc"],process.env);
await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"ticket:retire-emitter-handoffs",maximumElapsedMilliseconds:180000},capabilities,Date.now()),async(original:any)=>{
 const control=routing.createIssuedResourceControlV1(original,"ticket:retire-emitter-handoffs",0);
 await cache.withRepositoryCacheStoreV1(root,"products",original,control,async(store:any,phase:any)=>{
  const namespace=join(store.root,"er"),rows:{path:string;id:string;identity:string}[]=[];
  await store.recheck();census();const ns=lstatSync(namespace);if(!ns.isDirectory()||ns.isSymbolicLink())throw Error("Ordinary handoff namespace required");
  for(const name of readdirSync(namespace)){
   if(!/^[a-f0-9]{32}$/.test(name))continue;if(rows.length>=49)throw Error("Candidate scope exceeds 49");
   const path=join(namespace,name),st=lstatSync(path,{bigint:true});
   if(!st.isDirectory()||st.isSymbolicLink()||Number(st.mtimeMs)>cutoff)continue;
   const replyPath=join(path,"handoff.json"),manifestPath=join(path,".semio-artifact.json"),replyStat=lstatSync(replyPath),manifestStat=lstatSync(manifestPath);
   if(!replyStat.isFile()||replyStat.isSymbolicLink()||replyStat.nlink!==1||replyStat.size>schema.definitions.Protocol.const.maximumBytes||!manifestStat.isFile()||manifestStat.isSymbolicLink()||replyStat.mtimeMs>cutoff||manifestStat.mtimeMs>cutoff)continue;
   const reply=JSON.parse(readFileSync(replyPath,"utf8")),manifest=await manifestReader.readArtifactPublicationManifestV1(path,{control:phase,signal:phase.signal});
   if(validateJsonSchemaSubset(schema.definitions.Reply,reply,schema).length||reply.request.id!==name||reply.request.platform!=="darwin")continue;
   const request=handoff.descriptorEmitterReleaseArtifactRequestV1(store.root,reply.request);
   if(resolve(request.path)!==path||manifest.version!==1||manifest.owner!==request.owner||!Array.isArray(manifest.files)||!manifest.files.includes("handoff.json"))continue;
   rows.push({path,id:name,identity:[st.dev,st.ino,st.mtimeNs].join(":")});
  }
  const du=rows.length?execFileSync("/usr/bin/du",["-sk",...rows.map(row=>row.path)],{encoding:"utf8"}).trim().split("\n").map(line=>Number(line.trim().split(/\s+/)[0])):[];
  if(du.length!==rows.length||du.some(value=>!Number.isSafeInteger(value)||value<0))throw Error("Exact bounded handoff size required");
  const before=space(root),imageBefore=space(store.root);
  console.log(JSON.stringify({mode,count:rows.length,allocatedBytes:du.reduce((sum,value)=>sum+value*1024,0),hostFreeBytes:before,imageFreeBytes:imageBefore,ids:rows.map(row=>row.id)}));
  if(mode==="retire"){
   census();await store.recheck();
   for(const row of rows){const st=lstatSync(row.path,{bigint:true});if([st.dev,st.ino,st.mtimeNs].join(":")!==row.identity)throw Error("Handoff identity changed");}
   const result=await publication.retireArtifactDirectoriesV1(rows.map(row=>row.path),{leaseDirectory:join(root,".cache/b/l/m/data"),signal:phase.signal,control:phase});
   await store.recheck();
   console.log(JSON.stringify({retired:result.retired.length,held:result.held.length,hostFreeBytes:space(root),imageFreeBytes:space(store.root)}));
  }
 });
});
