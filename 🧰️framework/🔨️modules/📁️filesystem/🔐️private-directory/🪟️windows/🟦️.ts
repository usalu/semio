/** 🪟 Pins physical Windows directories and creates storage with one protected current-account DACL. */
import{createRequire}from"node:module";
import{win32}from"node:path";

const readControl=0x20000, readAttributes=0x80, appendData=4, genericWrite=0x40000000;
const reparse=0x400, directoryFlag=0x10, openReparse=0x00200000, backup=0x02000000;
const invalidHandle=0xffffffffffffffffn, fullAccess=0x1f01ff;

export type WindowsPrivateFactsV1=Readonly<{directory:boolean;reparse:boolean;owner:boolean;protected:boolean;
 count:number;kind:number;flags:number;mask:number;size:number;trustee:boolean}>;

export function windowsPrivateFactsAdmittedV1(facts:WindowsPrivateFactsV1):boolean{
 return !facts.reparse&&facts.owner&&facts.count===1&&facts.kind===0&&facts.mask===fullAccess&&facts.size>=12&&facts.trustee
  &&(facts.directory?facts.protected&&facts.flags===3:(facts.flags&~0x10)===0);
}

function bind(){
 const{dlopen,ptr,read,FFIType:t}=createRequire(import.meta.url)("bun:ffi") as typeof import("bun:ffi");
 const kernel=dlopen("kernel32.dll",{
   GetCurrentProcess:{args:[],returns:t.u64},
   GetLastError:{args:[],returns:t.u32},
   LocalFree:{args:[t.ptr],returns:t.ptr},
   CloseHandle:{args:[t.u64],returns:t.i32},
   CreateDirectoryW:{args:[t.ptr,t.ptr],returns:t.i32},
   CreateFileW:{args:[t.ptr,t.u32,t.u32,t.ptr,t.u32,t.u32,t.u64],returns:t.u64},
   GetFileInformationByHandleEx:{args:[t.u64,t.u32,t.ptr,t.u32],returns:t.i32},
   WriteFile:{args:[t.u64,t.ptr,t.u32,t.ptr,t.ptr],returns:t.i32},
 }).symbols;
 const acl=dlopen("advapi32.dll",{
   OpenProcessToken:{args:[t.u64,t.u32,t.ptr],returns:t.i32},
   GetTokenInformation:{args:[t.u64,t.u32,t.ptr,t.u32,t.ptr],returns:t.i32},
   ConvertSidToStringSidW:{args:[t.ptr,t.ptr],returns:t.i32},
   ConvertStringSecurityDescriptorToSecurityDescriptorW:{args:[t.ptr,t.u32,t.ptr,t.ptr],returns:t.i32},
   GetSecurityInfo:{args:[t.u64,t.u32,t.u32,t.ptr,t.ptr,t.ptr,t.ptr,t.ptr],returns:t.u32},
   GetSecurityDescriptorControl:{args:[t.ptr,t.ptr,t.ptr],returns:t.i32},
   GetAce:{args:[t.ptr,t.u32,t.ptr],returns:t.i32},
   EqualSid:{args:[t.ptr,t.ptr],returns:t.i32},
 }).symbols;
 return{kernel,acl,ptr,read};
}
type Binding=ReturnType<typeof bind>;
let system:Binding|undefined;
const denied=()=>Object.assign(Error("Private storage owned by the current account required"),{code:"EACCES"});
const failed=(status:number)=>Object.assign(Error("Windows private storage operation failed ("+status+")"),{
 code:status===2||status===3?"ENOENT":status===80||status===183?"EEXIST":"EACCES",errno:status,
});
const wide=(text:string)=>Buffer.from(text+"\0","utf16le");
const pointer=(buffer:BigUint64Array)=>Number(buffer[0]);
const leaf=(name:string)=>name.length>0&&name!=="."&&name!==".."&&!/[\/\\:\0]|[. ]$/u.test(name);
const extended=(path:string)=>wide(path.startsWith("\\\\?\\")?path:path.startsWith("\\\\")?"\\\\?\\UNC\\"+path.slice(2):"\\\\?\\"+path);

function withAccount<R>(api:Binding,use:(sid:number)=>R):R{
 const{kernel,acl,ptr}=api,result=new BigUint64Array(1);
 if(!acl.OpenProcessToken(kernel.GetCurrentProcess(),8,ptr(result)))throw failed(kernel.GetLastError());
 const token=result[0]!,size=new Uint32Array(1);
 try{
  acl.GetTokenInformation(token,1,null,0,ptr(size));
  if(size[0]!<8||size[0]!>4096)throw denied();
  const data=new BigUint64Array(Math.ceil(size[0]!/8));
  if(!acl.GetTokenInformation(token,1,ptr(data),size[0]!,ptr(size)))throw failed(kernel.GetLastError());
  const sid=pointer(data);
  if(!sid)throw denied();
  return use(sid);
 }finally{kernel.CloseHandle(token);}
}

function attributes<R>(api:Binding,sid:number,inherit:boolean,use:(attributes:Buffer)=>R):R{
 const{kernel,acl,ptr,read}=api,next=new BigUint64Array(1);
 if(!acl.ConvertSidToStringSidW(BigInt(sid),ptr(next)))throw failed(kernel.GetLastError());
 const sidText=pointer(next);
 let account="";
 try{
  for(let i=0;i<256;i++){
   const character=read.u16(sidText,2*i);
   if(character===0)break;
   account+=String.fromCharCode(character);
  }
  if(!/^S-1-(?:\d+-){1,15}\d+$/u.test(account))throw denied();
 }finally{kernel.LocalFree(BigInt(sidText));}
 const text=wide("O:"+account+"D:P(A;"+(inherit?"OICI":"")+";FA;;;"+account+")");
 if(!acl.ConvertStringSecurityDescriptorToSecurityDescriptorW(ptr(text),1,ptr(next),null))throw failed(kernel.GetLastError());
 const descriptor=pointer(next),result=Buffer.alloc(24);
 result.writeUInt32LE(result.length);
 result.writeBigUInt64LE(next[0]!,8);
 try{return use(result);}finally{kernel.LocalFree(BigInt(descriptor));}
}

function physical(api:Binding,handle:bigint,directory:boolean):boolean{
 const{kernel,ptr}=api,info=new Uint32Array(2);
 if(!kernel.GetFileInformationByHandleEx(handle,9,ptr(info),info.byteLength))throw failed(kernel.GetLastError());
 const flags=info[0]!;
 return (flags&reparse)===0&&((flags&directoryFlag)!==0)===directory;
}

function verify(api:Binding,handle:bigint,sid:number,directory:boolean):void{
 if(!physical(api,handle,directory))throw denied();
 const{kernel,acl,ptr,read}=api,owner=new BigUint64Array(1),dacl=new BigUint64Array(1),data=new BigUint64Array(1);
 const result=acl.GetSecurityInfo(handle,1,5,ptr(owner),null,ptr(dacl),null,ptr(data));
 if(result!==0)throw failed(result);
 const descriptor=pointer(data),control=new Uint16Array(1),revision=new Uint32Array(1);
 try{
  const ownerAddress=pointer(owner),daclAddress=pointer(dacl);
  if(!ownerAddress||!daclAddress||!descriptor)throw denied();
  if(!acl.GetSecurityDescriptorControl(BigInt(descriptor),ptr(control),ptr(revision)))throw failed(kernel.GetLastError());
  const count=read.u16(daclAddress,4),next=new BigUint64Array(1);
  if(count!==1)throw denied();
  if(!acl.GetAce(BigInt(daclAddress),0,ptr(next)))throw failed(kernel.GetLastError());
  const ace=pointer(next);
  if(!ace)throw denied();
  const size=read.u16(ace,2),facts={directory,reparse:false,owner:acl.EqualSid(BigInt(sid),BigInt(ownerAddress))!==0,
   protected:(control[0]!&0x1000)!==0,count,kind:read.u8(ace),flags:read.u8(ace,1),mask:read.u32(ace,4),
   size,trustee:size>=12&&acl.EqualSid(BigInt(sid),BigInt(ace+8))!==0};
  if(!windowsPrivateFactsAdmittedV1(facts))throw denied();
 }finally{if(descriptor)kernel.LocalFree(BigInt(descriptor));}
}

export type WindowsPrivateDirectoryV1=Readonly<{file(name:string,contents:Uint8Array,append?:boolean):void;verifyFile(name:string):void}>;

export function withWindowsPrivateDirectoryV1<R>(path:string,create:boolean,body:(directory:WindowsPrivateDirectoryV1)=>R):R{
 if(process.platform!=="win32"||!["x64","arm64"].includes(process.arch))throw denied();
 const normalized=path.replaceAll("/","\\");
 const full=normalized.startsWith("\\\\?\\UNC\\")?"\\\\"+normalized.slice(8)
  :/^\\\\\?\\[a-z]:\\/iu.test(normalized)?normalized.slice(4):normalized;
 const root=win32.parse(full).root,parts=full.slice(root.length).split("\\");
 if(!/^(?:[a-z]:\\|\\\\[^\\]+\\[^\\]+\\)$/iu.test(root)||full.length>256||!parts.every(leaf))throw denied();
 const api=system??=bind(),{kernel,ptr}=api;
 const open=(name:string,access:number,sharing:number,disposition:number,flags:number,security?:Buffer)=>{
  const raw=extended(name),handle=kernel.CreateFileW(ptr(raw),access,sharing,security?ptr(security):null,disposition,flags,0n);
  if(handle===invalidHandle)throw failed(kernel.GetLastError());
  return handle;
 };
 return withAccount(api,sid=>{
  const held:bigint[]=[];
  const pin=(name:string)=>{
   const handle=open(name,readControl|readAttributes,3,3,backup|openReparse);
   held.push(handle);
   if(!physical(api,handle,true))throw denied();
  };
  const pathOf=(name:string)=>{
   if(!leaf(name)||full.length+name.length+1>256)throw denied();
   return win32.join(full,name);
  };
  try{
   pin(root);
   let path=root;
   for(const [index,name] of parts.entries()){
    path=win32.join(path,name);
    if(create&&index===parts.length-1)attributes(api,sid,true,security=>{
     const raw=extended(path);
     if(!kernel.CreateDirectoryW(ptr(raw),ptr(security)))throw failed(kernel.GetLastError());
    });
    pin(path);
   }
   verify(api,held.at(-1)!,sid,true);
   const file=(name:string,contents:Uint8Array,append=false)=>attributes(api,sid,false,security=>{
    const handle=open(pathOf(name),readControl|(append?appendData:genericWrite),7,append?4:1,openReparse,security);
    try{
     verify(api,handle,sid,false);
     if(contents.byteLength!==0){
      const written=new Uint32Array(1);
      if(!kernel.WriteFile(handle,ptr(contents),contents.byteLength,ptr(written),null))throw failed(kernel.GetLastError());
      if(written[0]!==contents.byteLength)throw Error("Incomplete private file write");
     }
    }finally{kernel.CloseHandle(handle);}
   });
   const verifyFile=(name:string)=>{
    const handle=open(pathOf(name),readControl,7,3,openReparse);
    try{verify(api,handle,sid,false);}finally{kernel.CloseHandle(handle);}
   };
   return body({file,verifyFile});
  }finally{for(const handle of held.reverse())kernel.CloseHandle(handle);}
 });
}
