import assert from "node:assert/strict";
import sharp from "sharp";
import {fixture,makeReferences,makeCapture,inspectCapture} from "./draw-zoom-detail-oracle-dec30.mjs";
import scene from "./draw-raster-handoff-fixture-dec30.json" with {type:"json"};

const secondHeight=fixture.height+2*scene.secondImagePadding;
const secondY=scene.separation-scene.secondImagePadding;
const markerSpan=fixture.region.width-8;
const swap=([r,g,b])=>[b,g,r];
export const palettes=[fixture.fiducials,fixture.fiducials.map(swap)];
export const detailSizes=[[fixture.qualitySide,fixture.height*fixture.qualitySide/fixture.width],[fixture.qualitySide,secondHeight*fixture.qualitySide/fixture.width]];
export {fixture,scene};

function swapChannels(data){
 const output=Buffer.from(data);
 for(let at=0;at<output.length;at+=3){output[at]=data[at+2];output[at+2]=data[at];}
 return output;
}
function raw(data,height){return sharp(data,{raw:{width:fixture.width,height,channels:3},limitInputPixels:fixture.width*height});}

/** 🖼️ Authors two independent, lossless images with distinguishable detail dimensions. */
export async function makeRasterHandoff(){
 const first=await makeReferences(),second=Object.fromEntries(Object.entries(first).map(([key,data])=>[key,swapChannels(data)]));
 const rows=Buffer.alloc(fixture.width*secondHeight*3);
 for(let at=0;at<rows.length;at+=3){rows[at]=fixture.background[2];rows[at+1]=fixture.background[1];rows[at+2]=fixture.background[0];}
 second.source.copy(rows,fixture.width*scene.secondImagePadding*3);
 const pngs=await Promise.all([raw(first.source,fixture.height).png().toBuffer(),raw(rows,secondHeight).png().toBuffer()]);
 const images=[[0,fixture.height],[secondY,secondHeight]].map(([y,height],index)=>
  '<image x="0" y="'+y+'" width="'+fixture.width+'" height="'+height+'" href="data:image/png;base64,'+pngs[index].toString("base64")+'"/>');
 const stageHeight=secondY+secondHeight;
 const svg=Buffer.from('<svg xmlns="http://www.w3.org/2000/svg" width="'+fixture.width+'" height="'+stageHeight+'" viewBox="0 0 '+fixture.width+' '+stageHeight+'">'+images.join("")+'</svg>');
 return {svg,refs:[first,second],pngs,stageHeight};
}

/** 📍️ Locates both reference patches and estimates zoom without private interaction state. */
export async function locateRasterHandoff(buffer){
 const {data,info}=await sharp(buffer).ensureAlpha().raw().toBuffer({resolveWithObject:true});
 const measured=palettes.map(palette=>palette.map(()=>[0,0,0]));
 for(let y=0;y<info.height;y++)for(let x=0;x<info.width;x++){
  const at=(y*info.width+x)*4;
  if(data[at+3]<245)continue;
  for(let image=0;image<2;image++)for(let marker=0;marker<4;marker++){
   const [r,g,b]=palettes[image][marker];
   if(Math.abs(data[at]-r)>24||Math.abs(data[at+1]-g)>24||Math.abs(data[at+2]-b)>24)continue;
   const hit=measured[image][marker];hit[0]+=x+.5;hit[1]+=y+.5;hit[2]++;
  }
 }
 return measured.map(markers=>{
  if(markers.some(row=>row[2]===0))return null;
  const coordinates=markers.map(([x,y,count])=>[x/count,y/count]);
  const x=coordinates.reduce((sum,point)=>sum+point[0],0)/4,y=coordinates.reduce((sum,point)=>sum+point[1],0)/4;
  const scale=(coordinates[1][0]+coordinates[3][0]-coordinates[0][0]-coordinates[2][0])/(2*markerSpan);
  return scale>0?{x,y,scale}:null;
 });
}

/** 🧭️ Splits a camera translation into safe middle-button drags inside the visible pane. */
export function rasterHandoffPan(box,dx,dy){
 assert([box.x,box.y,box.width,box.height,dx,dy].every(Number.isFinite));
 const halfX=box.width/2-scene.canvasInset,halfY=box.height/2-scene.canvasInset;
 assert(halfX>0&&halfY>0);
 const steps=Math.max(1,Math.ceil(Math.abs(dx)/halfX),Math.ceil(Math.abs(dy)/halfY));
 const x=box.x+box.width/2,y=box.y+box.height/2;
 return Array.from({length:steps},()=>({from:[x,y],to:[x+dx/steps,y+dy/steps]}));
}

/** 🎚️ Scores either colour-coded capture against the same independently generated contrast oracle. */
export async function inspectRasterHandoff(bytes,index,refs){
 if(index===0)return inspectCapture(bytes,refs[0]);
 assert.equal(index,1);
 const {data,info}=await sharp(bytes,{limitInputPixels:fixture.region.width*fixture.region.height*fixture.scale**2}).ensureAlpha().raw().toBuffer({resolveWithObject:true});
 for(let at=0;at<data.length;at+=4){const red=data[at];data[at]=data[at+2];data[at+2]=red;}
 const normalized=await sharp(data,{raw:{width:info.width,height:info.height,channels:4}}).png().toBuffer();
 return inspectCapture(normalized,refs[0]);
}

/** 🔬️ Checks the independent preview and refinement controls for both images. */
export async function rasterHandoffControls(refs){
 return Promise.all(refs.map(async (reference,index)=>({
  preview:await inspectRasterHandoff(await makeCapture(reference.preview),index,refs),
  detail:await inspectRasterHandoff(await makeCapture(reference.quality),index,refs),
 })));
}

/** 🚥 Holds only the previously visible image's refinement decode inside the test page. */
export function installRasterHandoffProbe(sizes){
 const decode=HTMLImageElement.prototype.decode;
 let unblock;
 const blocked=new Promise(resolve=>{unblock=resolve;});
 const gate={requests:[0,0],released:false,release(){this.released=true;unblock();}};
 Object.defineProperty(globalThis,"__drawRasterHandoff",{value:gate,configurable:true});
 HTMLImageElement.prototype.decode=async function(){
  const url=this.currentSrc||this.src;
  if(url.startsWith("data:image/png;base64,")){
   let image=-1;
   try{
    const bytes=atob(url.slice(22,70));
    const word=at=>[0,1,2,3].reduce((value,index)=>value*256+bytes.charCodeAt(at+index),0);
    image=sizes.findIndex(([width,height])=>bytes.length>=24&&word(16)===width&&word(20)===height);
   }catch{}
   if(image>=0)gate.requests[image]++;
   if(image===0&&!gate.released)await blocked;
  }
  return decode.call(this);
 };
}
