import{lstatSync,mkdirSync,opendirSync}from"node:fs";
import{dirname,join}from"node:path";
import{createHash}from"node:crypto";
import{installVerifiedNativeBackingV1}from"../../../🌱️birth/📦️import/🟦️.ts";
import{nativeImageRootV1}from"../../../🌐️platform/📋️contract/🟦️.ts";
import{observeNativeImageMountDirectoryV1,requireEmptyNativeImageMountDirectoryV1}from"../../../🌐️platform/📋️contract/📂️mount/🟦️.ts";
import{readNativeBootSessionV1,readNativeImageAncestryV1}from"../../../🌐️platform/🥾️boot/🟦️.ts";
import{readNativeImageRetirementFileV1}from"../../../📄️retirement-file/🟦️.ts";
import{syncNativeCleanupDirectoryV1}from"../../♻️retirement/💾️durability/🟦️.ts";
import{publishPersistentNativeReceiptV1}from"../🧾️receipt/🟦️.ts";

type Install=Parameters<typeof installVerifiedNativeBackingV1>[0];
type Request=Install&Readonly<{filesystemBytes:number;maximumPhysicalBytes:number;receiptSha256?:string}>;

function inventory(path:string,names:readonly string[],check:()=>void):void{
 check();
 const dir=opendirSync(path);
 try{
  for(let count=0;;count++){
   check();const row=dir.readSync();if(!row)break;
   if(count>=names.length||!names.includes(row.name))throw Error("Foreign Native import entry retained");
  }
 }finally{dir.closeSync();}
 check();
}

function receiptAt(path:string):Record<string,unknown>|undefined{
 if(!lstatSync(path,{throwIfNoEntry:false}))return undefined;
 const bytes=readNativeImageRetirementFileV1(path,4096).bytes;
 try{
  const value:unknown=JSON.parse(bytes.toString("utf8"));
  if(!value||typeof value!=="object"||Array.isArray(value))throw Error("Foreign Native import receipt retained");
  return value as Record<string,unknown>;
 }catch(error){if(error instanceof SyntaxError)return undefined;throw error;}
}

/** 🥾️ Prepares a charged Darwin image with its own published receipt before the normal receiver activates it. */
export async function preparePersistentNativeImportedBackingV1(request:Request,check:()=>void):Promise<string>{
 const {root,stage,directory,leaseDirectory,claim,writer,control,filesystemBytes,maximumPhysicalBytes}=request;
 const childRoot=nativeImageRootV1(directory),backing=join(directory,"fixed.dmg"),receipt=join(directory,"image.json");
 check();
 const outer=lstatSync(root);
 if(!outer.isDirectory()||outer.isSymbolicLink()||stage===backing||claim.byteLength>maximumPhysicalBytes)throw Error("Exact bounded State import root required");
 const namespace=dirname(directory);
 if(!lstatSync(namespace,{throwIfNoEntry:false})){
  if(dirname(namespace)!==root)throw Error("Exact State import namespace directly under the image root required");
  check();mkdirSync(namespace,{mode:0o700});
  await syncNativeCleanupDirectoryV1(root,root,check);
 }
 const parent=lstatSync(namespace);
 if(!parent.isDirectory()||parent.isSymbolicLink()||parent.dev!==outer.dev)throw Error("Exact same-volume State import parent required");
 if(!lstatSync(directory,{throwIfNoEntry:false})){
  check();mkdirSync(directory,{mode:0o700});
  await syncNativeCleanupDirectoryV1(root,dirname(directory),check);
 }
 const child=lstatSync(directory);
 if(!child.isDirectory()||child.isSymbolicLink()||child.dev!==outer.dev)throw Error("Foreign State import directory retained");
 inventory(directory,["m","fixed.dmg","image.json"],check);
 const exactDirectory=()=>{
  check();
  const current=lstatSync(directory);
  if(!current.isDirectory()||current.isSymbolicLink()||current.dev!==child.dev||current.ino!==child.ino)throw Error("Native import directory changed");
 };
 exactDirectory();
 const digest=()=>createHash("sha256").update(readNativeImageRetirementFileV1(receipt,4096).bytes).digest("hex");
 const settled=receiptAt(receipt);
 if(settled){
  const file=lstatSync(backing);
  if(lstatSync(stage,{throwIfNoEntry:false})||!file.isFile()||file.isSymbolicLink()||file.nlink!==1||file.dev!==child.dev||String(file.ino)!==claim.ino||file.size!==claim.byteLength||settled.dev===undefined||String(settled.dev)!==claim.dev||settled.ino!==file.ino||settled.size!==file.size||settled.filesystemBytes!==filesystemBytes||settled.maximumPhysicalBytes!==maximumPhysicalBytes)throw Error("Foreign published Native import backing retained");
  const hash=digest();
  if(request.receiptSha256!==undefined){if(hash!==request.receiptSha256)throw Error("Durable Native import receipt changed");}
  else{
   const mount=lstatSync(childRoot);
   if(!mount.isDirectory()||mount.isSymbolicLink()||mount.dev!==child.dev)throw Error("Unbound Native import is already active");
   const binding=observeNativeImageMountDirectoryV1(childRoot);
   const requireInactive=()=>requireEmptyNativeImageMountDirectoryV1(childRoot,binding,exactDirectory);
   await installVerifiedNativeBackingV1(request,requireInactive);
   if(digest()!==hash)throw Error("Native import receipt changed before settlement");
  }
  exactDirectory();
  return hash;
 }
 if(request.receiptSha256!==undefined)throw Error("Durable Native import receipt is missing");
 if(!lstatSync(childRoot,{throwIfNoEntry:false})){
  exactDirectory();mkdirSync(childRoot,{mode:0o700});
  await syncNativeCleanupDirectoryV1(root,directory,exactDirectory);
 }
 const mount=lstatSync(childRoot);
 if(!mount.isDirectory()||mount.isSymbolicLink()||mount.dev!==child.dev)throw Error("Exact inactive Native import mount directory required");
 const mountDirectory=observeNativeImageMountDirectoryV1(childRoot);
 const requireInactive=()=>{
  exactDirectory();
  requireEmptyNativeImageMountDirectoryV1(childRoot,mountDirectory,exactDirectory);
 };
 requireInactive();
 await installVerifiedNativeBackingV1(request,requireInactive);
 const file=lstatSync(backing),bootSession=await readNativeBootSessionV1(control,leaseDirectory),ancestry=readNativeImageAncestryV1(directory);
 const requireInstalled=()=>{
  requireInactive();
  const row=lstatSync(backing);
  if(!row.isFile()||row.isSymbolicLink()||row.nlink!==1||row.dev!==file.dev||row.ino!==file.ino||row.size!==file.size||row.mtimeMs!==file.mtimeMs||lstatSync(stage,{throwIfNoEntry:false}))throw Error("Installed Native import backing changed");
 };
 const bytes=Buffer.from(JSON.stringify({version:1,mountDirectory,bootSession,dev:file.dev,ino:file.ino,size:file.size,ancestry,filesystemBytes,maximumPhysicalBytes})+"\n");
 publishPersistentNativeReceiptV1({directory,leaseDirectory,proof:writer,control,bytes,checkParent:requireInstalled});
 requireInstalled();
 return digest();
}
