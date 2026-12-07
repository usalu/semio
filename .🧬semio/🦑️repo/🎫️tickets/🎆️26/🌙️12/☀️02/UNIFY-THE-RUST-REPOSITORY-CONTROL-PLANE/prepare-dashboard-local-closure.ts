/** 🧰️ Completes the private stage from real authorizer reads of the sealed checkout. */
import{createHash}from"node:crypto";
import{lstatSync,mkdirSync,readFileSync,renameSync,writeFileSync}from"node:fs";
import{dirname,join,relative,resolve,sep}from"node:path";
import{pathToFileURL}from"node:url";

const stage=resolve(process.argv[2]!);
const witnessFile=join(stage,".proof-source.json");
const witness=JSON.parse(readFileSync(witnessFile,"utf8")) as {source:string;sourceDigest:string;root:string;bytes:number;files:Record<string,string>};
const sha=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
if(witness.root!==stage||!stage.startsWith("/Volumes/semio-input-proof/n/rp-"))throw Error("Exact private physical fixture required");
const physicalRows=readFileSync(join(witness.source,".snapshot.rows"));
if(sha(physicalRows)!==witness.sourceDigest)throw Error("Exact sealed Source rows required");
const sealed=new Map<string,string>();
for(const row of physicalRows.toString().split("\n")){
 const [kind,path,digest]=row.split("\t");
 if(kind==="f")sealed.set(path!,digest!);
}

const additions=new Set<string>();
function restore(path:string):boolean{
 const destination=resolve(stage,path);
 if(!destination.startsWith(stage+sep)||destination.length>256||lstatSync(destination,{throwIfNoEntry:false}))return false;
 const expected=sealed.get(path);
 if(!expected)return false;
 const bytes=readFileSync(join(witness.source,path));
 if(sha(bytes)!==expected)throw Error("Sealed authority file drift: "+path);
 if(Object.keys(witness.files).length>=10000||witness.bytes+bytes.byteLength>200*1024*1024)throw Error("Bounded physical source fixture required");
 mkdirSync(dirname(destination),{recursive:true});
 writeFileSync(destination,bytes,{flag:"wx"});
 witness.files[path]=expected;
 witness.bytes+=bytes.byteLength;
 additions.add(path);
 return true;
}
function restoreDirectory(path:string):boolean{
 if(path.startsWith("..")||!lstatSync(join(witness.source,path),{throwIfNoEntry:false})?.isDirectory())return false;
 const descendants=[...sealed.keys()].filter(name=>name.startsWith(path+"/"));
 if(descendants.length>256)throw Error("Private source directory is too broad: "+path);
 for(const child of descendants)restore(child);
 return !!descendants.length;
}

const library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const build=library+"/🏗️build";
const registry=JSON.parse(readFileSync(join(stage,library,"../🚀️launcher/🗂️registry/🔣️.json"),"utf8"));
const authorizer=await import(pathToFileURL(join(stage,library,"⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts")).href);
const captures:unknown[]=[];
try{
 for(const entry of [registry.implementation.entries.build.script,build+"/⌨️command/⚙️runtime/🟦️.ts",build+"/📜️script.ts",
  build+"/⌨️command/📦️dependencies/🟦️.ts",build+"/⌨️command/🏃️task/🟦️.ts"]){
  const signal=AbortSignal.timeout(90000);
  for(let attempt=0;;attempt++){
   try{
    const captured=await authorizer.captureNxAuthorizerSourcesV1(stage,entry,signal,{installed:true,
     probe:(kind:string,path:string)=>{if(kind==="read")restore(path);}});
    captures.push({entry,files:captured.manifest.sources.length,packageMarks:captured.manifest.resolutions.length});
    break;
   }catch(error){
    const failure=error as NodeJS.ErrnoException;
    if(attempt>=5||!failure.path||failure.code!=="ENOENT")throw error;
    const path=relative(stage,failure.path);
    if(!restore(path)&&!restoreDirectory(path))throw error;
   }
  }
 }
}finally{
 const candidate=witnessFile+".new";
 writeFileSync(candidate,JSON.stringify(witness),{flag:"wx"});
 renameSync(candidate,witnessFile);
 console.log(JSON.stringify({source:witness.sourceDigest,files:Object.keys(witness.files).length,added:[...additions].sort(),captures}));
}
