import sharp from "sharp";
import {fileURLToPath} from "node:url";
const root=new URL("../🗑️generated/goofy/",import.meta.url),file=(s:string)=>fileURLToPath(new URL(s,root));
const [target,...names]=process.argv.slice(2);
const tiles=[];
for(const [i,name] of names.entries()){
 const im=sharp(file(name+".png"));const meta=await im.metadata();
 if(name.endsWith("-500"))im.extract({left:0,top:0,width:meta.width,height:Math.min(390,meta.height)});
 const tile=await im.resize({width:485,height:455,fit:"contain",background:"white"}).toBuffer();
 tiles.push({input:tile,left:(i%3)*485,top:Math.floor(i/3)*455});
}
await sharp({create:{width:Math.min(3,names.length)*485,height:Math.ceil(names.length/3)*455,channels:3,background:"white"}}).composite(tiles).png().toFile(file(target+".png"));
