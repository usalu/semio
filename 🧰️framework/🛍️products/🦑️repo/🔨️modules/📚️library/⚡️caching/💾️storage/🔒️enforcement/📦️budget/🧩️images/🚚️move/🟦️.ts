import{copyFileSync,lstatSync,mkdirSync,readdirSync,readlinkSync,renameSync,rmdirSync,symlinkSync,unlinkSync}from"node:fs";
import{join}from"node:path";

/** 🏷️ The prefix of the directory that holds the files of a key while they move into its image. */
export const REPOSITORY_RELAYOUT_ASIDE_V1=".relayout-";
/** ⚠️ A move that stopped because the host volume would fall below the reserve; the files already moved stay moved and a repeat resumes. */
export class RepositoryRelayoutSpaceErrorV1 extends Error{readonly freeBytes:number;readonly needBytes:number;constructor(freeBytes:number,needBytes:number){super("Host volume free "+freeBytes+" bytes, move needs "+needBytes);this.freeBytes=freeBytes;this.needBytes=needBytes;}}
/** 🚚️ Moves a directory tree into another, resumable and atomic per file: a file is copied beside its target under a part name and renamed into place (a crash leaves the source whole and at most a part file the next run overwrites), the source is removed only after the target is complete, a target that already has the size of its source is taken as done (a crash between rename and removal), a full volume (`ENOSPC` or the reserve) ends the run with `RepositoryRelayoutSpaceErrorV1` leaving every unmoved file in place. Returns the bytes moved. */
export function moveRelayoutTreeV1(source:string,target:string,ports:Readonly<{check:()=>void;free:()=>number;reserveBytes:number;progress?:(bytes:number)=>void}>):number{
 let moved=0;mkdirSync(target,{recursive:true});
 for(const entry of readdirSync(source)){
  ports.check();const from=join(source,entry),to=join(target,entry),row=lstatSync(from);
  if(row.isDirectory())moved+=moveRelayoutTreeV1(from,to,ports);
  else if(row.isSymbolicLink()){const link=readlinkSync(from);try{unlinkSync(to);}catch{}symlinkSync(link,to);unlinkSync(from);}
  else if(row.isFIFO()||row.isSocket())unlinkSync(from);
  else if(row.isFile()){
   const done=(()=>{try{const there=lstatSync(to);return there.isFile()&&there.size===row.size;}catch{return false;}})();
   if(!done){
    const free=ports.free();if(free<row.size+ports.reserveBytes)throw new RepositoryRelayoutSpaceErrorV1(free,row.size+ports.reserveBytes);
    const part=to+REPOSITORY_RELAYOUT_PART_V1;
    try{copyFileSync(from,part);renameSync(part,to);}
    catch(error){try{unlinkSync(part);}catch{}if((error as NodeJS.ErrnoException).code==="ENOSPC")throw new RepositoryRelayoutSpaceErrorV1(ports.free(),row.size+ports.reserveBytes);throw error;}
    moved+=row.size;ports.progress?.(row.size);
   }
   unlinkSync(from);
  }
  else throw Error("Unsupported cache relayout entry: "+from);
 }
 rmdirSync(source);return moved;
}
/** 🏷️ The suffix of a file while it is copied into its target. */
export const REPOSITORY_RELAYOUT_PART_V1=".relayout-part";
/** 📏️ The bytes of the files below a directory (what a move of it adds to its target image); links and special files count nothing. */
export function relayoutTreeBytesV1(directory:string):number{
 let bytes=0;
 try{for(const entry of readdirSync(directory)){const path=join(directory,entry),row=lstatSync(path);if(row.isDirectory())bytes+=relayoutTreeBytesV1(path);else if(row.isFile())bytes+=row.size;}}catch{}
 return bytes;
}
