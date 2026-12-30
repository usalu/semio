/** 🧭️ Build an independent asymmetric WebP EXIF orientation witness. */
import sharp from "sharp";
import {writeFile} from "node:fs/promises";
const input=Buffer.from([255,0,0,255,0,255,0,255,0,0,255,255,255,255,0,255,0,255,255,255,255,0,255,255]);
const rows=[];for(const orientation of [2,6]){const data=await sharp(input,{raw:{width:3,height:2,channels:4}}).withMetadata({orientation}).webp({lossless:true}).toBuffer();const out=await sharp(data).autoOrient().ensureAlpha().raw().toBuffer({resolveWithObject:true});rows.push({orientation,data:[...data],width:out.info.width,height:out.info.height,rgba:[...out.data]});}
await writeFile(`${import.meta.dir}/🗑️generated/webp-orientation-audit.json`,JSON.stringify({rows}));console.log(`Sharp verified ${rows.length} WebP rows`);
