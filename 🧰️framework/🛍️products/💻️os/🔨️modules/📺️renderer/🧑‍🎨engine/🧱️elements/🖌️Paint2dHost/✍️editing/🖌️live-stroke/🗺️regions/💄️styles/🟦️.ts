/** 💄️ Layer styles for the region preview: each styled layer becomes a group of its effect planes around its
 * rendered content, the twin of the styled stack pass of the compositor, but filled tile by tile. A tile reads the content
 * within the style's reach around it, so it equals the whole rendering, and painting a layer only empties the tiles the
 * change can reach. */
import {RasterStackRegions,type RasterStackLayer} from "../../../../../../../../../../../🔨️modules/🔲️pixels/🧩️compositing/🗂️layers/🟦️.ts";
import {inverse,multiply,type CompositeAffine} from "../../../../../../../../../../../🔨️modules/🔲️pixels/🧩️compositing/🟦️.ts";
import {stylePlanes} from "../../../../../../../../../../../🔨️modules/🔲️pixels/💄️layer-style/🖼️render/🟦️.ts";
import type {LayerStyle} from "../../../../../../../../../../../🔨️modules/🔲️pixels/💄️layer-style/🟦️.ts";

export type Box=readonly [number,number,number,number];
type Image={width:number;height:number;pixels:Uint8Array};
type Node=Record<string,unknown>&{id:string;kind:string;visible?:boolean;clipping?:boolean;style?:LayerStyle|null;children?:Node[]};

const TILE=64;
const IDENTITY:CompositeAffine=[1,0,0,1,0,0];
const placed=(matrix:CompositeAffine)=>({a:matrix[0],b:matrix[1],c:matrix[2],d:matrix[3],x:matrix[4],y:matrix[5]});
const affine=(value:unknown):CompositeAffine=>{const t=value as {a:number;b:number;c:number;d:number;x:number;y:number};return [t.a,t.b,t.c,t.d,t.x,t.y];};
export const styled=(layer:{style?:LayerStyle|null}):boolean=>Object.values(layer.style??{}).some(Boolean);

/** 🖊️ Whether a style paints anything atop its content. */
const atop=(style:LayerStyle):boolean=>!!((style.outline&&style.outline.position!=="outside")||style.innerShadow||style.innerGlow||style.colorOverlay||style.gradientOverlay);

/** 🖼️ One styled layer: the regions that render it alone, where its content lies, and its planes. */
export class StylePlanesOf {
  private readonly ready=new Set<number>();
  readonly content:Image;
  readonly under:Image;
  readonly over:Image|null;
  readonly regions:RasterStackRegions;
  private readonly style:LayerStyle;
  private readonly origin:readonly [number,number];
  readonly pad:number;
  /** 🔗️ The styled layers inside this one, whose planes its content reads. */
  readonly inner:readonly StylePlanesOf[];
  /** 🆔️ Every layer inside this one, itself included. */
  readonly holds:ReadonlySet<string>;

  constructor(regions:RasterStackRegions,bounds:Box,style:LayerStyle,inner:readonly StylePlanesOf[],holds:ReadonlySet<string>){
    this.regions=regions;this.style=style;this.inner=inner;this.holds=holds;this.origin=[bounds[0],bounds[1]];
    const width=Math.max(1,Math.ceil(bounds[2]-bounds[0])),height=Math.max(1,Math.ceil(bounds[3]-bounds[1]));
    this.pad=stylePlanes({width:1,height:1,pixels:new Uint8Array(4)},style).pad;
    const plane=(w:number,h:number):Image=>({width:w,height:h,pixels:new Uint8Array(w*h*4)});
    this.content=plane(width,height);
    this.under=plane(width+2*this.pad,height+2*this.pad);
    this.over=atop(style)?plane(width+2*this.pad,height+2*this.pad):null;
  }

  /** 📍️ The layer of plane `image` in the frame `parent`: its pixels lie on the content's own grid, `pad` out. */
  layer(id:string,image:Image,parent:CompositeAffine,clipping:boolean):RasterStackLayer {
    const shift=image===this.content?0:this.pad,centre:CompositeAffine=[1,0,0,1,this.origin[0]-shift+image.width/2,this.origin[1]-shift+image.height/2];
    return {kind:"pixel",id,imageKey:id,width:image.width,height:image.height,visible:true,clipping,opacity:1,blendMode:"normal",transform:placed(multiply(inverse(parent),centre))};
  }

  /** 🧹️ Empties every tile a change inside the document box can reach. */
  invalidate([left,top,right,bottom]:Box):void {
    const columns=Math.ceil(this.under.width/TILE),x=this.origin[0]-this.pad,y=this.origin[1]-this.pad;
    for(let row=Math.max(0,Math.floor((top-this.pad-y)/TILE));row*TILE<Math.min(this.under.height,bottom+this.pad-y);row++)
      for(let column=Math.max(0,Math.floor((left-this.pad-x)/TILE));column*TILE<Math.min(this.under.width,right+this.pad-x);column++)this.ready.delete(row*columns+column);
  }

  /** 🧱️ Fills every empty tile that shows inside the document box. */
  ensure([left,top,right,bottom]:Box):void {
    const columns=Math.ceil(this.under.width/TILE),x=this.origin[0]-this.pad,y=this.origin[1]-this.pad;
    for(let row=Math.max(0,Math.floor((top-y)/TILE));row*TILE<Math.min(this.under.height,bottom-y);row++)
      for(let column=Math.max(0,Math.floor((left-x)/TILE));column*TILE<Math.min(this.under.width,right-x);column++)
        if(!this.ready.has(row*columns+column)){this.fill(column*TILE,row*TILE);this.ready.add(row*columns+column);}
  }

  private fill(left:number,top:number):void {
    const width=Math.min(TILE,this.under.width-left),height=Math.min(TILE,this.under.height-top),reach=2*this.pad+1;
    const x0=Math.max(0,Math.min(this.content.width-1,left-reach)),y0=Math.max(0,Math.min(this.content.height-1,top-reach));
    const x1=Math.max(x0+1,Math.min(this.content.width,left+width+1)),y1=Math.max(y0+1,Math.min(this.content.height,top+height+1));
    for(const inner of this.inner)inner.ensure([this.origin[0]+x0,this.origin[1]+y0,this.origin[0]+x1,this.origin[1]+y1]);
    while(!this.regions.advance(1048576).done);
    const window=this.regions.region({x:this.origin[0]+x0,y:this.origin[1]+y0,width:x1-x0,height:y1-y0}),planes=stylePlanes(window,this.style,{x:-x0,y:-y0,width:this.content.width,height:this.content.height});
    const copy=(from:Image,to:Image,fromX:number,fromY:number,toX:number,toY:number,w:number,h:number)=>{
      for(let line=0;line<h;line++){
        const sy=fromY+line,at=((toY+line)*to.width+toX)*4;
        to.pixels.fill(0,at,at+w*4);
        if(sy<0||sy>=from.height)continue;
        const start=Math.max(0,-fromX),end=Math.min(w,from.width-fromX);
        if(end>start)to.pixels.set(from.pixels.subarray((sy*from.width+fromX+start)*4,(sy*from.width+fromX+end)*4),at+start*4);
      }
    };
    copy(planes.under,this.under,left-x0,top-y0,left,top,width,height);
    if(this.over&&planes.over)copy(planes.over,this.over,left-x0,top-y0,left,top,width,height);
    const cx=left-this.pad,cy=top-this.pad,cw=Math.min(this.content.width,cx+width)-Math.max(0,cx),ch=Math.min(this.content.height,cy+height)-Math.max(0,cy);
    if(cw>0&&ch>0)copy(window,this.content,Math.max(0,cx)-x0,Math.max(0,cy)-y0,Math.max(0,cx),Math.max(0,cy),cw,ch);
  }
}

/** 🏗️ Replaces every shown styled layer of the tree by its group of planes, inner ones first, adding the planes to
 * `images`; answers the new tree and the planes, inner before outer. */
export function styleStack(layers:readonly Node[],images:Record<string,Image>):{layers:Node[];planes:StylePlanesOf[]} {
  const planes:StylePlanesOf[]=[];
  const holds=(layer:Node,into:Set<string>)=>{into.add(layer.id);for(const child of layer.children??[])holds(child,into);return into;};
  const visit=(list:readonly Node[],parent:CompositeAffine,shown:boolean,found:StylePlanesOf[]):Node[]=>{
    const out:Node[]=[];
    for(let at=0;at<list.length;at++){
      const layer=list[at]!,visible=shown&&layer.visible!==false,own:StylePlanesOf[]=[];
      let next=layer.children?{...layer,children:visit(layer.children,multiply(parent,affine(layer.transform)),visible,own)}:layer;
      if(visible&&styled(layer)&&(layer.kind==="pixel"||layer.kind==="group")){
        const alone={...next,style:null,visible:true,clipping:false,opacity:1,blendMode:"normal"};
        const regions=new RasterStackRegions({layers:[{kind:"group",id:"\u0001frame",visible:true,opacity:1,blendMode:"normal",transform:placed(parent),children:[alone as unknown as RasterStackLayer]}],images});
        const bounds=regions.bounds();
        if(bounds){
          const made=new StylePlanesOf(regions,bounds,layer.style!,own,holds(layer,new Set())),key=(part:string)=>"\u0001style "+layer.id+" "+part;
          images[key("under")]=made.under;images[key("content")]=made.content;
          const children:Node[]=[made.layer(key("under"),made.under,parent,false) as unknown as Node,made.layer(key("content"),made.content,parent,false) as unknown as Node];
          if(!layer.clipping)while(list[at+1]?.clipping)children.push(list[++at]!);
          if(made.over){images[key("over")]=made.over;children.push(made.layer(key("over"),made.over,parent,true) as unknown as Node);}
          next={kind:"group",id:layer.id,visible:layer.visible!==false,clipping:layer.clipping??false,opacity:layer.opacity,blendMode:layer.blendMode,transform:placed(IDENTITY),children};
          planes.push(...own,made);found.push(made);out.push(next);continue;
        }
      }
      planes.push(...own);found.push(...own);out.push(next);
    }
    return out;
  };
  return {layers:visit(layers,IDENTITY,true,[]),planes};
}
