import {createHash} from "node:crypto";

/** 🖼️ Independent digest of a single static PNG-derived Raster image's canonical fields. */
export function rasterPngContentId(width:number,height:number,rgba:Uint8Array,metadata:readonly {key:string;value:string}[],colorspace=1,icc?:Uint8Array,delay=0):string {
 const word=(n:number,width:number)=>{const b=Buffer.alloc(width);if(width===8)b.writeBigUInt64LE(BigInt(n));else b.writeUInt32LE(n);return b;};
 const fields:Uint8Array[]=[Buffer.from("stdio.semio.image"),word(width,4),word(height,4),Buffer.from([colorspace,8]),word(1,8),word(delay,4),rgba,Buffer.from([icc?1:0])];
 if(icc)fields.push(icc);
 fields.push(word(metadata.length,8));
 for(const row of metadata)fields.push(Buffer.from(row.key),Buffer.from(row.value));
 const hash=createHash("sha256");
 for(const field of fields){hash.update(word(field.length,8));hash.update(field);}
 return "raster-asset-"+hash.digest("hex").slice(0,16);
}
