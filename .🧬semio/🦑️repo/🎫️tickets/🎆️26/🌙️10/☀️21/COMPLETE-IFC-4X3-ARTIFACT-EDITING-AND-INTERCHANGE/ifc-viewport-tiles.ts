/** 🖥️ Partitions large drawing buffers while retaining whole-frame paint order. */
import type {GpuFacePass,ScreenTriangle} from "./ifc-mixed-gpu-face-plan.ts";

export type ViewportTile=Readonly<{left:number;top:number;width:number;height:number}>;
type ImageSize=Readonly<{width:number;height:number}>;
type TilePlan<I extends ImageSize>={tile:ViewportTile;pass:GpuFacePass<I>};
const tileEdge=1024,axisLimit=4096,fullFramePixels=2_097_152,maxPixels=8_388_608,maxReferences=262_144;

export function makeViewportTiles(width:number,height:number):ViewportTile[]|undefined{
 if(![width,height].every(size=>Number.isSafeInteger(size)&&size>0&&size<=axisLimit)||width*height>maxPixels)return;
 if(width*height<=fullFramePixels)return [{left:0,top:0,width,height}];
 const tiles:ViewportTile[]=[];
 for(let top=0;top<height;top+=tileEdge)for(let left=0;left<width;left+=tileEdge)
  tiles.push({left,top,width:Math.min(tileEdge,width-left),height:Math.min(tileEdge,height-top)});
 return tiles;
}

function local(triangle:ScreenTriangle,tile:ViewportTile):ScreenTriangle{
 const [a,b,c]=triangle;
 return [[a[0]-tile.left,a[1]-tile.top],[b[0]-tile.left,b[1]-tile.top],[c[0]-tile.left,c[1]-tile.top]];
}

function tileBox(triangle:ScreenTriangle){
 const [a,b,c]=triangle;
 return [Math.min(a[0],b[0],c[0]),Math.min(a[1],b[1],c[1]),Math.max(a[0],b[0],c[0]),Math.max(a[1],b[1],c[1])] as const;
}

function intersects(tile:ViewportTile,[left,top,right,bottom]:ReturnType<typeof tileBox>){
 return tile.left<right&&tile.left+tile.width>left&&tile.top<bottom&&tile.top+tile.height>top;
}

/** 🎨 Copies only the geometry relevant to each tile, keeping original UVs and paint order. */
export function* prepareViewportTilePlans<I extends ImageSize>(plan:GpuFacePass<I>,tiles:readonly ViewportTile[]):Generator<number,TilePlan<I>[]|undefined>{
 if(tiles.length===0||tiles.length>16)return;
 type Command=GpuFacePass<I>["commands"][number];
 const batches=tiles.map(tile=>({tile,commands:[] as Command[]}));
 const total=plan.commands.reduce((count,row)=>count+(row.kind==="texture"?1:row.triangles.length),0);
 if(total>349_525)return;
 let seen=0,references=0;
 for(const command of plan.commands){
  if(command.kind==="texture"){
   const box=tileBox(command.points);
   if(!box.every(Number.isFinite))return;
   for(const batch of batches)if(intersects(batch.tile,box)){
    if(++references>maxReferences)return;
    batch.commands.push({...command,points:local(command.points,batch.tile)});
   }
   if(++seen%256===0)yield seen/total;
   continue;
  }
  const visible=new Map<number,ScreenTriangle[]>();
  for(const triangle of command.triangles){
   const box=tileBox(triangle);
   if(!box.every(Number.isFinite))return;
   for(const [index,batch] of batches.entries()){
    if(!intersects(batch.tile,box))continue;
    if(++references>maxReferences)return;
    let geometry=visible.get(index);
    if(!geometry){geometry=[];visible.set(index,geometry);}
    geometry.push(local(triangle,batch.tile));
   }
   if(++seen%256===0)yield seen/total;
  }
  for(const [index,triangles] of visible)batches[index]!.commands.push({...command,triangles});
 }
 return batches.map(({tile,commands})=>({tile,pass:{commands,picks:[]}}));
}
