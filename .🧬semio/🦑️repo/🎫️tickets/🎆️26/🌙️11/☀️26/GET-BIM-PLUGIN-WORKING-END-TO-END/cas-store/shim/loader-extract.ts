import type{ClosureRefusalCodeV1}from"./types.ts";
export function admitManifestImagesV1(value:{root:string;files:{path:string;sha256:string;size:number;imports:Record<string,string>}[]},blobs:string|undefined,limits:{maximumFileBytes:number;maximumSourceBytes:number},hash:(bytes:Uint8Array)=>string,path:{join(...parts:string[]):string;isAbsolute(value:string):boolean},fs:{openSync(file:string,flags:number):number;fstatSync(descriptor:number,options:{bigint:true}):{isFile():boolean;size:bigint};readSync(descriptor:number,buffer:Buffer,offset:number,length:number,position:number):number;closeSync(descriptor:number):void;constants:{O_RDONLY:number;O_NOFOLLOW?:number}},check:()=>void,refuse:(code:ClosureRefusalCodeV1,fields:Readonly<Record<string,string>>)=>Error):{images:{has(name:string):boolean;get(name:string):Buffer|undefined;keys():Iterable<string>;[Symbol.iterator]():Iterator<[string,Buffer]>};resolutions:Map<string,Record<string,string>>}{
 if(typeof blobs!=="string"||!path.isAbsolute(blobs))throw refuse("implementation-image-required",{});
 const resolutions=new Map<string,Record<string,string>>(),rows=new Map<string,number>(),decoded=new Map<string,Buffer>();let total=0;
 for(let index=0;index<value.files.length;index++){
  const row=value.files[index]!;check();
  if(!row||Object.keys(row).sort().join(",")!=="imports,path,sha256,size"||typeof row.path!=="string"||path.isAbsolute(row.path)||row.path.includes(":")||row.path.includes(String.fromCharCode(92))||row.path.includes(String.fromCharCode(0))||row.path.split("/").some(part=>!part||part==="."||part==="..")||!Number.isSafeInteger(row.size)||row.size<0||!/^[a-f0-9]{64}$/.test(row.sha256??""))throw refuse("implementation-image-required",{});
  const name=path.join(value.root,row.path);total+=row.size;
  if(row.size>limits.maximumFileBytes||total>limits.maximumSourceBytes||name.length>256||rows.has(name))throw refuse("implementation-image-changed",{});
  if(!row.imports||typeof row.imports!=="object"||Array.isArray(row.imports))throw refuse("import-resolution-required",{});
  rows.set(name,index);resolutions.set(name,row.imports);
 }
 const read=(name:string,index:number):Buffer=>{
  const row=value.files[index]!;let descriptor:number|undefined;
  try{
   descriptor=fs.openSync(path.join(blobs,row.sha256.slice(0,2),row.sha256),fs.constants.O_RDONLY|(fs.constants.O_NOFOLLOW??0));
   const facts=fs.fstatSync(descriptor,{bigint:true});if(!facts.isFile()||facts.size!==BigInt(row.size))throw refuse("implementation-image-changed",{});
   const bytes=Buffer.allocUnsafe(row.size);for(let offset=0;offset<bytes.length;){check();const count=fs.readSync(descriptor,bytes,offset,bytes.length-offset,offset);if(!count)throw refuse("implementation-image-changed",{});offset+=count;}
   if(hash(bytes)!==row.sha256)throw refuse("implementation-image-changed",{});
   decoded.set(name,bytes);return bytes;
  }catch{throw refuse("implementation-image-changed",{});}
  finally{if(descriptor!==undefined)try{fs.closeSync(descriptor);}catch{}}
 };
 return{images:{has:name=>rows.has(name),get:name=>{const bytes=decoded.get(name);if(bytes)return bytes;const index=rows.get(name);return index===undefined?undefined:read(name,index);},keys:()=>rows.keys(),[Symbol.iterator]:()=>decoded.entries()},resolutions};
}
