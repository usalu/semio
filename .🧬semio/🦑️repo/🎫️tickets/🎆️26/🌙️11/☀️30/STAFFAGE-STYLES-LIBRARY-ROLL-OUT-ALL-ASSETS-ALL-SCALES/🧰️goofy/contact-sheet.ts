/** 🖼️ Review the three refreshed figures and repaired contacts at the indicated scale. */
import sharp from "sharp";
import {fileURLToPath} from "node:url";
const root=new URL("../🗑️generated/goofy/",import.meta.url),file=(s:string)=>fileURLToPath(new URL(s,root));
const groups=[["doctor-with-clipboard-50","cyclist-100","e-scooter-rider-100","elderly-person-knitting-100"],[50,100,200,500].map(n=>"e-scooter-rider-"+n+"-kicking-off"),[50,100,200,500].map(n=>"domestic-cat-"+n+"-sitting-tail-wrapped")];
for(const [i,names] of groups.entries()){
 const tiles=[];
 for(const [j,name] of names.entries()){
  const source=file(name+".png"),{width:w}=await sharp(source).metadata();
  const tile=await sharp(source).extract({left:0,top:21,width:w!,height:355}).resize(760,284,{fit:"contain",background:"white"}).toBuffer();
  tiles.push({input:tile,left:(j%2)*760,top:Math.floor(j/2)*284});
 }
 await sharp({create:{width:1520,height:568,channels:3,background:"white"}}).composite(tiles).png().toFile(file("ground-review-"+i+".png"));
}