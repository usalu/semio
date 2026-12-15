import {lstatSync,readdirSync} from "node:fs";
import {join} from "node:path";

/** 📏️ The bytes the bands of a sparse bundle occupy on the host (allocated blocks, not the declared size); 0 for anything that is not a bundle. See https://ss64.com/mac/hdiutil.html */
export function casVolumePhysicalBytesV1(bundle:string):number{
 let bytes=0;const bands=join(bundle,"bands");
 try{for(const name of readdirSync(bands))try{bytes+=lstatSync(join(bands,name)).blocks*512;}catch{}}catch{}
 return bytes;
}
