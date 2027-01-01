import {closeSync,constants,fsyncSync,lstatSync,mkdirSync,openSync,readdirSync,renameSync,rmSync,writeSync} from "node:fs";
import {join} from "node:path";
import {flushNativeDirectoryV1,nativeDirectoryAnchorBytesV1,nativeDirectoryLayoutV1,nativeDirectoryProtocolV1,observeNativeDirectoryStateV1,probeNativeDirectoryCaseSensitivityV1} from "DIRECTORY";

const identity=(path:string)=>{const row=lstatSync(path,{bigint:true});return{dev:String(row.dev),ino:String(row.ino),mode:Number(row.mode)};};
const writeWhole=(path:string,bytes:Uint8Array):void=>{const descriptor=openSync(path,constants.O_WRONLY|constants.O_CREAT|constants.O_EXCL|(constants.O_NOFOLLOW??0),0o600);try{if(writeSync(descriptor,bytes)!==bytes.length)throw Error("Complete adoption record required");fsyncSync(descriptor);}finally{closeSync(descriptor);}};

/** 🏷️ Makes a folder partition of a partition whose root `m` already holds content, without touching that content: the empty placeholder goes to `v`, the place it has in every attached partition, the receipt is written beside it, and the anchor comes last under its name, so until then the partition is what it was. Whoever works below `m` meanwhile keeps every path and every file. A partition with an anchor is refused; what an adoption that was cut off left (a receipt without an anchor, an empty `v`, the staged anchor) is taken up again. Call it under the exclusive lease of the partition.
 * @see ./🧪️tests/🏷️adoption.test.ts */
export function adoptNativeDirectoryV1(input:Readonly<{directory:string;filesystemBytes:number;maximumPhysicalBytes:number}>,probe:(directory:string)=>boolean=probeNativeDirectoryCaseSensitivityV1):void{
 const{directory,anchor,volume,root}=nativeDirectoryLayoutV1(input.directory),receipt=join(directory,nativeDirectoryProtocolV1().receipt),staged=join(directory,".adopting");
 const held=lstatSync(root);if(!held.isDirectory()||held.isSymbolicLink()||readdirSync(root).length===0)throw Error("Partition root with content required for adoption");
 if(readdirSync(directory).some(name=>name.startsWith("fixed.")))throw Error("Partition without any backing required for adoption");
 rmSync(staged,{force:true});rmSync(receipt,{force:true});
 const spare=lstatSync(volume,{throwIfNoEntry:false});
 if(spare===undefined)mkdirSync(volume,{mode:held.mode&0o7777});else if(!spare.isDirectory()||spare.isSymbolicLink()||readdirSync(volume).length>0)throw Error("Empty placeholder required for adoption");
 const underlying=identity(volume);
 writeWhole(staged,nativeDirectoryAnchorBytesV1({filesystemBytes:input.filesystemBytes,maximumPhysicalBytes:input.maximumPhysicalBytes,underlying,...probe(directory)?{}:{caseFold:"insensitive"as const}}));
 const file=lstatSync(staged);
 writeWhole(receipt,Buffer.from(JSON.stringify({version:1,mountDirectory:underlying,platform:process.platform,dev:file.dev,ino:file.ino,size:file.size,filesystemBytes:input.filesystemBytes,maximumPhysicalBytes:input.maximumPhysicalBytes})+"\n"));
 renameSync(staged,anchor);flushNativeDirectoryV1(directory);
 if(observeNativeDirectoryStateV1(directory)!=="attached")throw Error("Attached partition required after adoption");
}
