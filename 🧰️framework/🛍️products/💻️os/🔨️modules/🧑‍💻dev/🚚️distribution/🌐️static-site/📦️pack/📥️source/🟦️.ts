import {createHash} from "node:crypto";
import {constants,createReadStream,type BigIntStats} from "node:fs";
import {lstat,open,readdir} from "node:fs/promises";
import {join,resolve} from "node:path";
import {readArtifactPublicationManifestV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/📤️publication/📋️manifest/🟦️.ts";
import policy from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/📤️publication/📥️sources/🧬️schema/🔣️.json" with {type:"json"};

const limit=policy.properties,marker=".semio-artifact.json";
const identity=(s:BigIntStats)=>[s.dev,s.ino,s.mode,s.nlink,s.size,s.mtimeNs,s.ctimeNs].join(":");

/** 📥️ Admits an exact owned artifact inventory and detects any change while it is packed. */
export async function admitStaticSiteArtifactSourceV1(source:string,owner:string,signal:AbortSignal):Promise<Readonly<{paths:readonly string[];verify:(path:string,digest:string)=>void;recheck:()=>Promise<void>}>>{
 signal.throwIfAborted();
 const root=resolve(source),descriptor=identity(await lstat(join(root,marker),{bigint:true}));
 const manifest=await readArtifactPublicationManifestV1(root,{signal});if(manifest.owner!==owner)throw Error("Static site artifact owner mismatch");
 const paths=manifest.files,expected=[marker,...paths].sort();
 const inspect=async()=>{
  const names:string[]=[],fingerprints:string[]=[],digests=new Map<string,string>();let total=0,entries=0;
  const walk=async(relative:string,depth:number):Promise<void>=>{
   signal.throwIfAborted();if(depth>limit.maximumDepth.const||++entries>limit.maximumEntries.const)throw Error("Static site artifact inventory limit");const path=relative?join(root,...relative.split("/")):root,before=await lstat(path,{bigint:true});
   if(relative===marker&&identity(before)!==descriptor)throw Error("Static site artifact manifest changed");
   if(before.isSymbolicLink())throw Error("Static site artifact must be physical");
   if(before.isDirectory()){const children=(await readdir(path)).sort();for(const name of children)await walk(relative?relative+"/"+name:name,depth+1);const after=await lstat(path,{bigint:true});if(identity(before)!==identity(after))throw Error("Static site artifact directory changed");fingerprints.push("d:"+relative+":"+identity(after));return;}
   if(!before.isFile()||before.nlink!==1n)throw Error("Static site artifact must be a regular file");names.push(relative);if(names.length>limit.maximumFiles.const+1||(total+=Number(before.size))>limit.maximumPublicationBytes.const)throw Error("Static site artifact size limit");
   const file=await open(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0));try{if(identity(await file.stat({bigint:true}))!==identity(before))throw Error("Static site artifact changed");const hash=createHash("sha256"),stream=createReadStream(path,{fd:file.fd,autoClose:false,signal});for await(const chunk of stream){signal.throwIfAborted();hash.update(chunk as Buffer);}const after=await file.stat({bigint:true});if(identity(after)!==identity(before)||identity(await lstat(path,{bigint:true}))!==identity(before))throw Error("Static site artifact changed");const digest=hash.digest("hex");if(relative!==marker)digests.set(relative,digest);fingerprints.push("f:"+relative+":"+identity(after)+":"+digest);}finally{await file.close();}
  };
  await walk("",0);names.sort();if(JSON.stringify(names)!==JSON.stringify(expected))throw Error("Static site artifact inventory mismatch");
  return {fingerprints:createHash("sha256").update(JSON.stringify(fingerprints.sort())).digest("hex"),digests};
 };
 const original=await inspect();
 return Object.freeze({
  paths,
  verify(path:string,digest:string){
   signal.throwIfAborted();
   const expectedDigest=original.digests.get(path);
   if(expectedDigest===undefined||digest!==expectedDigest)throw Error(`Static site artifact digest differs from its admitted input: ${path}`);
  },
  async recheck(){
   if((await inspect()).fingerprints!==original.fingerprints)throw Error("Static site artifact changed during packing");
  },
 });
}
