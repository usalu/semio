import sharp from "sharp";
import {readdir} from "node:fs/promises";
import {fileURLToPath} from "node:url";
const root=new URL("../🗑️generated/goofy/",import.meta.url),file=(s:string)=>fileURLToPath(new URL(s,root));
const names=(await readdir(root)).filter(s=>s.includes("-target-")&&s.endsWith(".txt")&&!s.endsWith("-clip.txt")&&!s.endsWith("-schema.txt")).sort();const tiles=[];
for(let i=0;i<names.length;i++){const log=await Bun.file(file(names[i])).text();const path=log.match(/^picture: (.+)$/m)?.[1];if(!path)throw Error(names[i]);const im=sharp(path);const {width:w}=await im.metadata();const x=i%2*600,y=Math.floor(i/2)*350;
for(const [j,top] of [22,735].entries()){const pic=await sharp(path).extract({left:0,top,width:w,height:340}).resize({width:600,height:156,fit:"contain",background:"white"}).png().toBuffer();tiles.push({input:pic,top:y+28+j*157,left:x});}tiles.push({input:Buffer.from('<svg width="600" height="24"><text x="5" y="18" font-family="sans-serif" font-size="16">'+names[i].replace("-target-"," · ").replace(".txt","")+'</text></svg>'),left:x,top:y});}
await sharp({create:{width:1200,height:350*Math.ceil(names.length/2),channels:3,background:"white"}}).composite(tiles).png().toFile(file("targeted-contact.png"));