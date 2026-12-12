import {join,relative,isAbsolute} from "node:path";

type Facts=Readonly<{dev:number;ino:number;size:number;nlink:number;isDirectory():boolean;isFile():boolean;isSymbolicLink():boolean}>;
type Receipt=Readonly<{dev:number;ino:number;size:number}>;
export type Image=Readonly<{directory:string;root:string;backing:string;receipt:string}>;
type Lease=Readonly<{release():void}>;
type Reader=Readonly<{run<T>(body:()=>T|Promise<T>):Promise<T>;close():Promise<void>}>;
type Inventory=ReadonlyArray<Readonly<{image:string;mounts:readonly string[]}>>;
export type Port=Readonly<{
 stat(path:string):Facts;
 receipt(image:Image):Receipt;
 inventory():Promise<Inventory>;
 ancestry(image:Image):void;
 acquire(input:Readonly<{directory:string;resource:string;signal:AbortSignal;timeoutMs:number}>):Promise<Lease>;
 reader(input:Readonly<{leaseDirectory:string;imageDirectory:string;signal:AbortSignal;timeoutMs:number;port:{acquire(input:{leaseDirectory:string;resource:string;signal:AbortSignal;timeoutMs?:number}):Promise<Lease>}}>):Reader;
}>;
type Descriptor=Readonly<{controlDirectory:string;leaseDirectory:string;leases:Image;rust:Image;unitRoot:string}>;

/** 🧭 Names only the canonical repository paths, without accessing or opening the image. */
export function mountedUploaderDescriptorV1(input:Readonly<{controlDirectory:string;leaseDirectory:string;leasesDirectory:string;rustDirectory:string;unitRoot:string}>):Descriptor{
 const image=(directory:string):Image=>({directory,root:join(directory,"m"),backing:join(directory,"fixed.dmg"),receipt:join(directory,"image.json")});
 const leases=image(input.leasesDirectory),rust=image(input.rustDirectory);
 if(input.leaseDirectory!==join(leases.root,"data")||input.unitRoot!==join(rust.root,"u"))throw Error("Exact managed cache paths required");
 return Object.freeze({controlDirectory:input.controlDirectory,leaseDirectory:input.leaseDirectory,leases,rust,unitRoot:input.unitRoot});
}
const inside=(root:string,path:string)=>{const part=relative(root,path);return part!==""&&!isAbsolute(part)&&part!==".."&&!part.startsWith(".."+ (process.platform==="win32"?"\\":"/"));};

/** 🖼️ Checks one published backing and its unique mounted mapping; unmounted images refuse. */
export async function observeMountedUploaderImageV1(image:Image,port:Port):Promise<string>{
 const directory=port.stat(image.directory),backing=port.stat(image.backing),root=port.stat(image.root),receipt=port.receipt(image);
 if(!directory.isDirectory()||directory.isSymbolicLink()||!backing.isFile()||backing.isSymbolicLink()||backing.nlink!==1||backing.dev!==directory.dev||receipt.ino!==backing.ino||receipt.size!==backing.size||!root.isDirectory()||root.isSymbolicLink()||root.dev===directory.dev)throw Error("Mounted original image required");
 port.ancestry(image);
 const inventory=await port.inventory(),entries=inventory.filter(row=>row.image===image.backing),mounts=inventory.flatMap(row=>row.mounts.filter(path=>path===image.root));
 if(entries.length!==1||entries[0]!.mounts.length!==1||entries[0]!.mounts[0]!==image.root||mounts.length!==1)throw Error("Exact mounted image mapping required");
 const after=port.stat(image.root),file=port.stat(image.backing),again=port.receipt(image);
 if(after.dev!==root.dev||after.ino!==root.ino||file.dev!==backing.dev||file.ino!==backing.ino||file.size!==backing.size||again.dev!==receipt.dev||again.ino!==receipt.ino||again.size!==receipt.size)throw Error("Mounted image changed");
 return [root.dev,root.ino,backing.dev,backing.ino,backing.size].join(":");
}

/** 🔒 Runs a bounded unit-cache operation under nested managed readers; never opens or mounts an image. */
export async function withMountedUploaderV1<T>(descriptor:Descriptor,signal:AbortSignal,timeoutMs:number,port:Port,body:(unitRoot:string)=>Promise<T>):Promise<T>{
 if(!Number.isSafeInteger(timeoutMs)||timeoutMs<=0||!inside(descriptor.rust.root,descriptor.unitRoot)||!inside(descriptor.leases.root,descriptor.leaseDirectory))throw Error("Bounded managed uploader descriptor required");
 signal.throwIfAborted();
 const strict={acquire:async(input:{leaseDirectory:string;resource:string;signal:AbortSignal;timeoutMs?:number})=>{
  const directory=port.stat(input.leaseDirectory);if(!directory.isDirectory()||directory.isSymbolicLink())throw Error("Lease directory unavailable");
  const lease=await port.acquire({directory:input.leaseDirectory,resource:input.resource,signal:input.signal,timeoutMs:input.timeoutMs??timeoutMs});
  try{const after=port.stat(input.leaseDirectory);if(!after.isDirectory()||after.isSymbolicLink()||after.dev!==directory.dev||after.ino!==directory.ino)throw Error("Lease directory changed");return lease;}catch(error){lease.release();throw error;}
 }};
 const make=(leaseDirectory:string,imageDirectory:string)=>port.reader({leaseDirectory,imageDirectory,signal,timeoutMs,port:strict});
 const outer=make(descriptor.controlDirectory,descriptor.leases.directory);
 try{return await outer.run(async()=>{
  signal.throwIfAborted();const leaseStamp=await observeMountedUploaderImageV1(descriptor.leases,port),leasePath=port.stat(descriptor.leaseDirectory),leaseRoot=port.stat(descriptor.leases.root);
  if(!leasePath.isDirectory()||leasePath.isSymbolicLink()||leasePath.dev!==leaseRoot.dev)throw Error("Original mounted lease directory required");
  const inner=make(descriptor.leaseDirectory,descriptor.rust.directory);
  try{return await inner.run(async()=>{
   if(await observeMountedUploaderImageV1(descriptor.leases,port)!==leaseStamp)throw Error("Lease image changed");
   signal.throwIfAborted();const stamp=await observeMountedUploaderImageV1(descriptor.rust,port),unit=port.stat(descriptor.unitRoot),root=port.stat(descriptor.rust.root);
   if(!unit.isDirectory()||unit.isSymbolicLink()||unit.dev!==root.dev)throw Error("Original mounted unit root required");
   signal.throwIfAborted();const value=await body(descriptor.unitRoot);signal.throwIfAborted();
   const after=port.stat(descriptor.unitRoot);
   if(!after.isDirectory()||after.isSymbolicLink()||after.dev!==unit.dev||after.ino!==unit.ino||await observeMountedUploaderImageV1(descriptor.rust,port)!==stamp||await observeMountedUploaderImageV1(descriptor.leases,port)!==leaseStamp)throw Error("Mounted image changed");
   return value;
  });}finally{await inner.close();}
 });}finally{await outer.close();}
}
