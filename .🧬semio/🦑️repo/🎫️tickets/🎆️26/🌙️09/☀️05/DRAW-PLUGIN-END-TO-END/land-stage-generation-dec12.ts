/** 🔒️ Serializes synchronous operations against the same physical stage directory. */
export function withLandStageWriterV1<T>(directory:string,body:(directory:string)=>T):T {
 const root=realpathSync(directory),lock=preparePersistentPhysicalLockV1(join(root,".land-writer"));
 try {
  if(!lock.tryLock())throw Error("Land stage writer is busy");
  lock.verify();
  const result=body(root);
  if(result&&typeof (result as {then?:unknown}).then==="function")throw Error("Stage writer requires a synchronous operation");
  lock.verify();
  return result;
 } finally {lock.close();}
}

/** 🧭️ Binds a guarded stage to the canonical physical checkout that created it. */
export function landStageWorkspaceV1(root:string):string {
 const source=realpathSync(root),identity=statSync(source,{bigint:true});
 if(!identity.isDirectory())throw Error("Land stage workspace must be a directory");
 return landHashV1(Buffer.from(JSON.stringify([source,String(identity.dev),String(identity.ino)])));
}

type LandGenerationEditV1=Readonly<{path:string;base:string|null;after:string|null;executable:boolean;bytes:Uint8Array|null}>;
type LandStageGenerationV1=Readonly<{digest:string;edits:readonly LandGenerationEditV1[]}>;

/** 🧾️ Reads exact declared source bytes under the stage lock. A guarded caller supplies the published digest. */
export function landStageGenerationV1(root:string,directory:string,expected:string|undefined,limits:LandPolicyV1=rules):LandStageGenerationV1 {
 return withLandStageWriterV1(directory,stageRoot=>{
  const maximumManifestBytes=1024+limits.limits.maximumEntries*(224+6*limits.limits.maximumPathCharacters);
  const manifest=join(stageRoot,"stage.json"),original=readLandStageGenerationFileV1(manifest,maximumManifestBytes).bytes;
  const workspace=landStageWorkspaceV1(root),json:unknown=JSON.parse(original.toString("utf8"));
  if(validateLandDocumentV1("Stage",json).length)throw Error("Exact stage manifest required");
  const stage=json as LandStageV1;
  if(stage.workspace!==workspace||stage.after?.length)throw Error("Exact stage workspace and independent generation required");
  const paths=Object.keys(stage.bases).sort(),deletes=new Set(stage.deletes);
  if(paths.length>limits.limits.maximumEntries||deletes.size!==stage.deletes.length||
     [...deletes].some(path=>!Object.hasOwn(stage.bases,path)))throw Error("Exact bounded stage inventory required");
  const ancestors=new Set<string>();
  for(const path of paths){
   if(path.includes("\\")||path.split("/").some(part=>part===""||part==="."||part==="..")||
      landPathV1(root,root,path,limits)!==path)throw Error("Canonical stage path required");
   for(let at=path.lastIndexOf("/");at>0;at=path.lastIndexOf("/",at-1))ancestors.add(path.slice(0,at));
  }
  const tree=join(stageRoot,"tree"),roster=new Set<string>();
  const scan=(folder:string,prefix:string):void=>{
   const stat=lstatSync(folder,{throwIfNoEntry:false});
   if(!stat&&prefix==="")return;
   if(!stat?.isDirectory()||stat.isSymbolicLink())throw Error("Stage tree must contain physical directories");
   const directory=opendirSync(folder);
   try {
    for(let entry;entry=directory.readSync();){
     const path=prefix+entry.name;
     if(entry.isDirectory()&&ancestors.has(path))scan(join(folder,entry.name),path+"/");
     else if(entry.isFile()&&Object.hasOwn(stage.bases,path))roster.add(path);
     else throw Error("Stage tree entry is outside the declared inventory");
    }
   } finally {directory.closeSync();}
  };
  scan(tree,"");
  const edits:LandGenerationEditV1[]=[];
  let scanned=0;
  for(const path of paths){
   const base=stage.bases[path]!;
   if(deletes.has(path)){
    if(base===null||roster.has(path))throw Error("Exact guarded deletion requires a base and no payload");
    edits.push(Object.freeze({path,base,after:null,executable:false,bytes:null}));
    continue;
   }
   if(!roster.has(path)){
    if(base!==null)throw Error("Stage payload missing");
    continue;
   }
   const {bytes,executable}=readLandStageGenerationFileV1(join(tree,path),limits.limits.maximumBytes-scanned);
   scanned+=bytes.length;
   const after=landHashV1(bytes);
   if(base!==after)edits.push(Object.freeze({path,base,after,executable,bytes}));
  }
  if(!original.equals(readLandStageGenerationFileV1(manifest,maximumManifestBytes).bytes)||
     landStageWorkspaceV1(root)!==workspace)
   throw Error("Stage manifest changed during capture");
  const payload=edits.map(({path,base,after,executable,bytes})=>[path,base,after,executable,bytes?.length??0]);
  const digest=landHashV1(Buffer.from(JSON.stringify([1,workspace,stage.id,stage.lane,stage.title,paths.map(path=>[path,stage.bases[path]]),payload])));
  if(expected!==undefined&&expected!==digest)throw Error("Guarded stage generation does not match the pinned digest");
  return Object.freeze({digest,edits:Object.freeze(edits)});
 });
}

function readLandStageGenerationFileV1(file:string,maximumBytes:number):Readonly<{bytes:Buffer;executable:boolean}> {
 const before=lstatSync(file,{bigint:true});
 if(realpathSync(file)!==file||!before.isFile()||before.nlink!==1n||before.size>BigInt(maximumBytes))
  throw Error("Bounded physical stage payload required");
 const descriptor=openSync(file,constants.O_RDONLY|(constants.O_NOFOLLOW??0));
 try {
  if(!sameLandStageFileV1(before,fstatSync(descriptor,{bigint:true})))throw Error("Stage file changed during capture");
  const bytes=Buffer.alloc(Number(before.size));
  for(let offset=0;offset<bytes.length;){
   const count=readSync(descriptor,bytes,offset,bytes.length-offset,offset);
   if(!count)throw Error("Stage payload shortened");
   offset+=count;
  }
  if(!sameLandStageFileV1(before,fstatSync(descriptor,{bigint:true}))||
     !sameLandStageFileV1(before,lstatSync(file,{bigint:true}))||realpathSync(file)!==file)
   throw Error("Stage file changed during capture");
  return {bytes,executable:(before.mode&0o111n)!==0n};
 } finally {closeSync(descriptor);}
}

function sameLandStageFileV1(left:import("node:fs").BigIntStats,right:import("node:fs").BigIntStats):boolean {
 return left.dev===right.dev&&left.ino===right.ino&&left.size===right.size&&left.mode===right.mode&&
        left.nlink===right.nlink&&left.mtimeNs===right.mtimeNs&&left.ctimeNs===right.ctimeNs;
}
