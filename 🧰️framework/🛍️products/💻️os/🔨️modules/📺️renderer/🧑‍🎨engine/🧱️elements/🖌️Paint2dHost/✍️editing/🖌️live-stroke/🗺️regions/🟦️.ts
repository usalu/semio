/** 🗺️ The exact preview of a stroke on a layer in any stack: the changed rectangle of the document is composited again with
 * the compositor that draws the document, groups, masks, clipping and adjustment layers included, tile by tile within the
 * time a frame allows. A pixel that is not opaque cannot cover what still shows underneath, so from the first one on the
 * preview composites the whole page and, once it has, replaces the document's own picture. */
import {RasterStackRegions,type RasterStackLayer} from "../../../../../../../../../../🔨️modules/🔲️pixels/🧩️compositing/🗂️layers/🟦️.ts";
import {styleStack,type Box,type StylePlanesOf} from "./💄️styles/🟦️.ts";

export type Image={readonly width:number;readonly height:number;readonly pixels:Uint8Array};
type Rect={x:number;y:number;width:number;height:number};
type Node={id?:string;kind?:string;visible?:boolean;imageKey?:string|null;mask?:{enabled?:boolean;imageKey?:string|null}|null;children?:Node[]};

/** 🔲️ The side of one composited tile in document pixels. */
export const REGION_TILE=64;
const EDITED="\u0000drawn";

/** 🖊️ One layer whose pixels, or mask, the preview draws itself: the buffer stays borrowed. */
export type Drawn={readonly id:string;readonly target:"pixels"|"mask";readonly image:Image};
const parsed=(documentJson:string):{canvas?:Rect;layers?:Node[]}|null=>{try{return JSON.parse(documentJson) as {canvas?:Rect;layers?:Node[]};}catch{return null;}};

/** 🗃️ The image keys a composite of the document reads: the shown pictures and the enabled masks. */
export function regionImageKeys(documentJson:string):string[] {
  const keys=new Set<string>();
  const visit=(layers:Node[])=>{for(const layer of layers){if(layer.mask?.enabled&&layer.mask.imageKey)keys.add(layer.mask.imageKey);if(layer.imageKey)keys.add(layer.imageKey);if(layer.children)visit(layer.children);}};
  visit(parsed(documentJson)?.layers??[]);
  return [...keys];
}

export class RegionPreview {
  private readonly queue=new Set<number>();
  private readonly columns:number;
  private whole=false;

  private readonly regions:RasterStackRegions;
  private readonly drawn:readonly Drawn[];
  readonly page:Rect;
  readonly layers:readonly string[];

  private readonly planes:readonly StylePlanesOf[];

  private constructor(regions:RasterStackRegions,page:Rect,drawn:readonly Drawn[],layers:readonly string[],planes:readonly StylePlanesOf[]){
    this.planes=planes;this.regions=regions;this.page=page;this.drawn=drawn;this.layers=layers;
    this.columns=Math.ceil(page.width/REGION_TILE);
  }

  /** 🏗️ The composite of the document with the `drawn` buffers in place of those pictures, or `null` where it cannot be
   * composited here: a picture has not arrived, a drawn layer is not shown or the document holds something this compositor
   * does not know. */
  static create(documentJson:string,drawn:readonly Drawn[],images:ReadonlyMap<string,Image>):RegionPreview|null {
    const document=parsed(documentJson),page=document?.canvas,layers=document?.layers;
    if(!page||!layers||![page.x,page.y,page.width,page.height].every(Number.isInteger)||page.width<1||page.height<1)return null;
    const shown=new Map<string,Node>();
    const find=(list:Node[],visible:boolean)=>{for(const layer of list){if(layer.id&&visible&&layer.visible!==false)shown.set(layer.id,layer);if(layer.children)find(layer.children,visible&&layer.visible!==false);}};
    find(layers,true);
    const borrowed:Record<string,Image>={};
    for(const [index,{id,target,image}] of drawn.entries()){
      const layer=shown.get(id),key=EDITED+index;
      if(!layer||(target==="pixels"?layer.kind!=="pixel":!layer.mask?.enabled))return null;
      if(target==="pixels")layer.imageKey=key;else layer.mask!.imageKey=key;
      borrowed[key]=image;
    }
    for(const key of regionImageKeys(JSON.stringify({layers}))){
      const image=borrowed[key]??images.get(key);
      if(!image)return null;
      borrowed[key]=image;
    }
    try{
      const stack=styleStack(layers as never,borrowed as never);
      const regions=new RasterStackRegions({layers:stack.layers as unknown as RasterStackLayer[],images:borrowed,canvas:page});
      return new RegionPreview(regions,page,drawn,layers.flatMap(layer=>layer.id?[layer.id]:[]),stack.planes);
    }catch{return null;}
  }

  /** ✍️ Takes the samples of `rect` of the drawn layer `id` from `next` into its buffer and queues what they change. */
  change(id:string,rect:Rect,next:Uint8Array,target:"pixels"|"mask"="pixels"):void {
    const image=this.drawn.find(entry=>entry.id===id&&entry.target===target)?.image;
    if(!image)return;
    const stride=image.width*4;
    for(let y=rect.y;y<rect.y+rect.height;y++){const from=y*stride+rect.x*4;image.pixels.set(next.subarray(from,from+rect.width*4),from);}
    this.mark(id,rect,target);
  }

  /** 📌️ Queues what `rect`, in the image pixels of the layer `id` or of its mask, shows in the document. */
  mark(id:string,rect:Rect,target:"pixels"|"mask"="pixels"):void {
    const holding=this.planes.filter(plane=>plane.holds.has(id));
    const matrix=this.regions.placement(id,target)??holding[0]?.regions.placement(id,target);
    if(!matrix)return;
    const [a,b,c,d,e,f]=matrix;
    const corners=[[rect.x,rect.y],[rect.x+rect.width,rect.y],[rect.x,rect.y+rect.height],[rect.x+rect.width,rect.y+rect.height]].map(([x,y])=>[a*x!+c*y!+e,b*x!+d*y!+f] as const);
    let box:Box=[Math.min(...corners.map(p=>p[0])),Math.min(...corners.map(p=>p[1])),Math.max(...corners.map(p=>p[0])),Math.max(...corners.map(p=>p[1]))];
    for(const plane of holding){plane.invalidate(box);box=[box[0]-plane.pad,box[1]-plane.pad,box[2]+plane.pad,box[3]+plane.pad];}
    this.enqueue(box[0]-this.page.x,box[1]-this.page.y,box[2]-this.page.x,box[3]-this.page.y);
  }

  private enqueue(left:number,top:number,right:number,bottom:number):void {
    const x0=Math.max(0,Math.floor(left)),y0=Math.max(0,Math.floor(top)),x1=Math.min(this.page.width,Math.ceil(right)),y1=Math.min(this.page.height,Math.ceil(bottom));
    for(let row=Math.floor(y0/REGION_TILE);row*REGION_TILE<y1&&x0<x1;row++)for(let column=Math.floor(x0/REGION_TILE);column*REGION_TILE<x1;column++)this.queue.add(row*this.columns+column);
  }

  /** 🧩️ Composites queued tiles until `spent` says the frame is used up and hands each to `put` at its place on the page.
   * `waiting` while more are queued; `replaces` once the whole page is composited and has to hide the document's picture. */
  paint(put:(image:Image,x:number,y:number)=>void,spent:()=>boolean):{waiting:boolean;replaces:boolean} {
    while(!this.regions.advance(65536).done)if(spent())return {waiting:true,replaces:false};
    for(const tile of this.queue){
      this.queue.delete(tile);
      const x=(tile%this.columns)*REGION_TILE,y=Math.floor(tile/this.columns)*REGION_TILE;
      const area={x:this.page.x+x,y:this.page.y+y,width:Math.min(REGION_TILE,this.page.width-x),height:Math.min(REGION_TILE,this.page.height-y)};
      for(const plane of this.planes)plane.ensure([area.x,area.y,area.x+area.width,area.y+area.height]);
      const image=this.regions.region(area);
      put(image,x,y);
      if(!this.whole)for(let at=3;at<image.pixels.length;at+=4)if(image.pixels[at]!==255){this.whole=true;this.enqueue(0,0,this.page.width,this.page.height);break;}
      if(spent())break;
    }
    return {waiting:this.queue.size>0,replaces:this.whole&&this.queue.size===0};
  }
}
