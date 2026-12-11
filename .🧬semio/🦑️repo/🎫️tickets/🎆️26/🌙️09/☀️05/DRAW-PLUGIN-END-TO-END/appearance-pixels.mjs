/** 🎨️ Independently decodes a captured canvas and counts opaque pixels matching a fixture color. */
import sharp from "sharp";
export async function countPixels(png,rgb,tolerance){
 const {data,info}=await sharp(png).ensureAlpha().raw().toBuffer({resolveWithObject:true});let count=0;
 for(let i=0;i<data.length;i+=info.channels)if(rgb.every((value,c)=>Math.abs(data[i+c]-value)<=tolerance)&&data[i+3]===255)count++;
 return count;
}
