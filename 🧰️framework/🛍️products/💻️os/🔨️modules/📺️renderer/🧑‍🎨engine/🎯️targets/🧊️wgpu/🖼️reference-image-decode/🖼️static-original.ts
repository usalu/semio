import { referenceImageSourceDimensions } from "./🟦️.ts";

/** 🔎️ Restricts browser decoding to bounded, non-animated raster images. */
export function canvasOriginalImageInfo(bytes:Uint8Array,maximumSide=2048):{readonly width:number;readonly height:number;readonly mediaType:string} {
  const ascii=(start:number,n:number)=>String.fromCharCode(...bytes.subarray(start,start+n));
  const png=bytes.length>=24 && bytes[0]===137 && ascii(1,3)==="PNG";
  const gif=bytes.length>=13 && (ascii(0,6)==="GIF87a" || ascii(0,6)==="GIF89a");
  const webp=bytes.length>=20 && ascii(0,4)==="RIFF" && ascii(8,4)==="WEBP";
  const jpeg=bytes.length>=4 && bytes[0]===255 && bytes[1]===216 && bytes[2]===255;
  if(!png&&!gif&&!webp&&!jpeg)throw Error("canvas-original.unsupported-image");
  if(png){if(bytes[8]!==0||bytes[9]!==0||bytes[10]!==0||bytes[11]!==13||ascii(12,4)!=="IHDR")throw Error("canvas-original.png-header");for(let p=8;p+12<=bytes.length;){const n=new DataView(bytes.buffer,bytes.byteOffset+p,4).getUint32(0);if(n>bytes.length-p-12)throw Error("canvas-original.png-chunk");if(ascii(p+4,4)==="acTL")throw Error("canvas-original.animated");p+=12+n;}}
  if(webp){for(let p=12;p+8<=bytes.length;){const n=new DataView(bytes.buffer,bytes.byteOffset+p+4,4).getUint32(0,true);if(n>bytes.length-p-8)throw Error("canvas-original.webp-chunk");const tag=ascii(p,4);if(tag==="ANIM"||tag==="ANMF"||(tag==="VP8X"&&n>0&&(bytes[p+8]&2)!==0))throw Error("canvas-original.animated");p+=8+n+(n&1);}}
  if(gif){let p=13;const packed=bytes[10];if(packed&128)p+=3*(1<<((packed&7)+1));let frames=0;const blocks=()=>{while(p<bytes.length){const n=bytes[p++];if(n===0)return;if(n>bytes.length-p)throw Error("canvas-original.gif-block");p+=n;}throw Error("canvas-original.gif-block");};while(p<bytes.length){const tag=bytes[p++];if(tag===0x3b)break;if(tag===0x21){if(p>=bytes.length)throw Error("canvas-original.gif-block");p++;blocks();continue;}if(tag!==0x2c||p+9>bytes.length)throw Error("canvas-original.gif-block");frames++;const flags=bytes[p+8];p+=9;if(flags&128)p+=3*(1<<((flags&7)+1));if(p>=bytes.length)throw Error("canvas-original.gif-block");p++;blocks();}if(frames!==1)throw Error("canvas-original.animated");}
  const info=referenceImageSourceDimensions(bytes);if(info.width>maximumSide||info.height>maximumSide)throw Error("canvas-original.extent");return info;
}

