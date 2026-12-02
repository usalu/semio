import {fileURLToPath} from "node:url";
import sharp from "sharp";
import {readdir} from "node:fs/promises";
const root=new URL("../🗑️generated/goofy/",import.meta.url);
const file=(name:string)=>new URL(name,root);
const names=(await readdir(root)).filter(s=>s.endsWith("-ink-default.txt")).map(s=>s.replace("-ink-default.txt","")).sort();
const layers=[];
for (let i=0;i<names.length;i++){const im=sharp(fileURLToPath(file(names[i]+"-500.png")));const {width:w,height:h}=await im.metadata();const pic=await im.extract({left:0,top:15,width:w,height:Math.round(h*.32)-15}).resize({width:540,height:140,fit:"contain",background:"white"}).png().toBuffer();const x=(i%2)*540,y=Math.floor(i/2)*164;layers.push({input:pic,left:x,top:y+20},{input:Buffer.from('<svg width="540" height="20"><text x="5" y="16" font-family="sans-serif" font-size="15">'+names[i]+'</text></svg>'),left:x,top:y});}
await sharp({create:{width:1080,height:164*Math.ceil(names.length/2),channels:3,background:"white"}}).composite(layers).png().toFile(fileURLToPath(file("early-ink-contact.png")));
