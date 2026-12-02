import {constants, copyFileSync} from "node:fs";

/** 📋️ Copies a linked component exclusively, using copy-on-write where supported. */
export function copyLinkedComponentV1(source:string, target:string, copy:(source:string,target:string,flags:number)=>void=copyFileSync):void {
 copy(source,target,constants.COPYFILE_FICLONE|constants.COPYFILE_EXCL);
}
