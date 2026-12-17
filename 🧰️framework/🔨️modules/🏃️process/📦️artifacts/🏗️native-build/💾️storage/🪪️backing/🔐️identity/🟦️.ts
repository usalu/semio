import{constants,openSync,closeSync,readSync,fstatSync,lstatSync}from"node:fs";
import{nativeImageAsifMagicV1,NATIVE_IMAGE_BACKING_V1}from"../🟦️.ts";

export type NativeBackingIdentityV1=Readonly<{dev:string;ino:string;format:"raw"|"asif";size?:string}>;
/** 🪪️ Captures one regular single-link backing through a retained descriptor without following links. */
export function captureNativeBackingIdentityV1(path:string):NativeBackingIdentityV1{
 const before=lstatSync(path,{bigint:true});if(!before.isFile()||before.isSymbolicLink()||before.nlink!==1n)throw Error("Original single-link backing required");
 const fd=openSync(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0));try{const first=fstatSync(fd,{bigint:true});if(!first.isFile()||first.nlink!==1n||first.dev!==before.dev||first.ino!==before.ino)throw Error("Original backing descriptor required");const head=Buffer.alloc(NATIVE_IMAGE_BACKING_V1.asif.magic.length),count=readSync(fd,head,0,head.length,0),format=count===head.length&&nativeImageAsifMagicV1(head)?"asif":"raw",after=fstatSync(fd,{bigint:true}),named=lstatSync(path,{bigint:true});if(!named.isFile()||named.isSymbolicLink()||named.nlink!==1n||after.nlink!==1n||first.dev!==after.dev||first.ino!==after.ino||named.dev!==first.dev||named.ino!==first.ino||format==="raw"&&(first.size!==after.size||first.size!==named.size))throw Error("Original backing identity changed");return Object.freeze({dev:String(first.dev),ino:String(first.ino),format,...format==="raw"?{size:String(first.size)}:{}});}finally{closeSync(fd);}
}
/** ⚖️ Compares stable physical identity; only raw backing size is immutable. */
export function sameNativeBackingIdentityV1(a:NativeBackingIdentityV1,b:NativeBackingIdentityV1):boolean{return a.dev===b.dev&&a.ino===b.ino&&a.format===b.format&&(a.format==="asif"?a.size===undefined&&b.size===undefined:a.size!==undefined&&a.size===b.size);}

