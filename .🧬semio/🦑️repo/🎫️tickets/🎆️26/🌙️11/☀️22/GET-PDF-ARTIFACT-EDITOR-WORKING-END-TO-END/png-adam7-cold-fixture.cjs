const sharp=require("sharp");
const fs=require("node:fs/promises");
const path=require("node:path");
(async()=>{
 const w=17,h=13,raw=Buffer.alloc(w*h*4);
 const palette=[[0,0,0,0],[240,20,30,255],[10,230,60,255],[20,30,240,255]];
 for(let y=0;y<h;y++)for(let x=0;x<w;x++)raw.set(palette[(x+3*y)%4],(y*w+x)*4);
 const png=await sharp(raw,{raw:{width:w,height:h,channels:4}}).png({progressive:true,palette:true,colours:4,dither:0}).toBuffer();
 if(png[28]!==1||png[25]!==3)throw Error("expected Adam7 palette PNG");
 const out=path.join(__dirname,"🗑️generated");
 await fs.writeFile(path.join(out,"adam7-indexed.png"),png);
 console.log(JSON.stringify({width:w,height:h,bitDepth:png[24],colorType:png[25],bytes:png.length}));
})().catch(error=>{console.error(error);process.exitCode=1});
