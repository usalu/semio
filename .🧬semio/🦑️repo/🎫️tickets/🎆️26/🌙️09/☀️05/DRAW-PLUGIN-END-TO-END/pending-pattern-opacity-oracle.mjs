import {chromium} from "playwright";
import {readFile} from "node:fs/promises";
const [source,fixture]=await Promise.all([readFile(process.argv[2],"utf8"),readFile(process.argv[3],"utf8").then(JSON.parse)]);
const browser=await chromium.launch({headless:true,executablePath:process.env.CHROMIUM_PATH??chromium.executablePath()});
try{const page=await browser.newPage();const rows=await page.evaluate(async({source,fixture})=>{
 const url=URL.createObjectURL(new Blob([source],{type:"text/javascript"}));try{
  const {drawSceneNode}=await import(url),tile=document.createElement("canvas");tile.width=2;tile.height=2;const tc=tile.getContext("2d");tc.fillStyle="rgba(255,0,0,0.8)";tc.fillRect(0,0,2,2);
  const image=new Image();image.src=tile.toDataURL();await image.decode();const sources=new Map([["tile","tile-src"]]);
  const canvas=document.createElement("canvas");canvas.width=8;canvas.height=8;const ctx=canvas.getContext("2d"),segments=[{kind:"move",to:[1,4]},{kind:"line",to:[7,4]}];
  const sample=()=>Array.from(ctx.getImageData(4,4,1,1).data);return fixture.cases.map(row=>{
   const layer={segments,opacity:fixture.layerOpacity,stroke:{width:4,color:fixture.strokeColor,paint:{kind:"pattern",asset:"tile",width:2,height:2,opacity:row.opacity}}};
   ctx.clearRect(0,0,8,8);drawSceneNode(ctx,layer,new Map(),1,sources);const pending=sample();
   ctx.clearRect(0,0,8,8);drawSceneNode(ctx,layer,new Map([["tile-src",image]]),1,sources);const loaded=sample();
   ctx.clearRect(0,0,8,8);ctx.strokeStyle=`rgba(255,0,0,${row.alpha})`;ctx.lineWidth=4;ctx.beginPath();ctx.moveTo(1,4);ctx.lineTo(7,4);ctx.stroke();const oracle=sample();
   return {name:row.name,pending,loaded,oracle};
  });
 }finally{URL.revokeObjectURL(url);}
},{source,fixture});console.log(rows);for(const row of rows)for(const state of [row.pending,row.loaded])for(let i=0;i<4;i++)if(Math.abs(state[i]-row.oracle[i])>2)throw Error(`opacity mismatch ${row.name}: ${state} vs ${row.oracle}`);
}finally{await browser.close();}
