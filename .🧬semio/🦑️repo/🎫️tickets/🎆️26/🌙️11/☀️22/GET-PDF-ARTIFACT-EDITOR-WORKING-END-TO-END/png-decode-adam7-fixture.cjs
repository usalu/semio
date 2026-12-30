const sharp = require("sharp");
const path = require("node:path");
const fs = require("node:fs/promises");
async function make(w,h){
 const raw=Buffer.alloc(w*h*4);
 for(let y=0;y<h;y++)for(let x=0;x<w;x++){
  const at=(y*w+x)*4, opaque=(x+2*y)%5!==0;
  raw[at]=opaque?(x*17+y*3)%256:0;
  raw[at+1]=opaque?(x*7+y*29)%256:0;
  raw[at+2]=opaque?(x*19+y*11)%256:0;
  raw[at+3]=opaque?255:0;
 }
 const out=await sharp(raw,{raw:{width:w,height:h,channels:4}}).png({progressive:true,compressionLevel:9}).toBuffer();
 if(out[28]!==1||out[24]!==8||out[25]!==6)throw Error("unexpected IHDR");
 const dir=path.join(__dirname,"🗑️generated");
 await fs.mkdir(dir,{recursive:true});
 await fs.writeFile(path.join(dir,`adam7-${w}x${h}.png`),out);
 await fs.writeFile(path.join(dir,`adam7-${w}x${h}.rgba`),raw);
 console.log(JSON.stringify({w,h,pngBytes:out.length,rgbaBytes:raw.length}));
}
(async()=>{const rows=JSON.parse(await fs.readFile(path.join(__dirname,"png-decode-adam7-cases.json"),"utf8"));for(const row of rows.cases)await make(row.width,row.height)})().catch(e=>{console.error(e);process.exitCode=1});
