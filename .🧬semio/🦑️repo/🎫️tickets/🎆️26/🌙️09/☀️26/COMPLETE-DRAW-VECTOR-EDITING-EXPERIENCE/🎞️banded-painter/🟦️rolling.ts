/** 🌀️ Painting in row bands where a blurred scope is a stage of its own: its content is painted ahead of the output band by
 * the reach of the blur, its rows stay in a rolling filter across bands, and the band receives the filtered rows as one placed
 * picture. No buffer grows with the blur, and the pixels are those of painting in one piece. */
import type {CompositeEffect} from "@semio-tech/framework/pixels/compositing";
import {effectSpread} from "@semio-tech/framework/pixels/compositing";
import type {RetainedWorkLedger} from "../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/🟦️.ts";
import {RasterSceneJob,type RasterSceneInput,type RasterSceneNode} from "../🟦️.ts";

const UNIT=65025;
type Pass={readonly size:number;readonly left:number;readonly weights:readonly number[]|null};
function passes(deviation:number):Pass[]{
 if(deviation<=0)return[];
 if(deviation<2){const radius=Math.ceil(3*deviation),kernel=Array.from({length:radius*2+1},(_,at)=>Math.exp(-((at-radius)**2)/(2*deviation*deviation))),sum=kernel.reduce((total,value)=>total+value,0);return[{size:kernel.length,left:radius,weights:kernel.map(value=>value/sum)}];}
 const size=Math.floor(deviation*3*Math.sqrt(2*Math.PI)/4+0.5),half=size>>1,box=(width:number,left:number):Pass=>({size:width,left,weights:null});
 return size%2?[box(size,half),box(size,half),box(size,half)]:[box(size,half),box(size,half-1),box(size+1,half)];
}
/** ↔️ One box or Gaussian pass along a row of premultiplied integer samples. */
function alongRow(row:Float64Array,pass:Pass):Float64Array{
 const columns=row.length/4,out=new Float64Array(row.length);
 for(let x=0;x<columns;x++)for(let c=0;c<4;c++){
  let sum=0;for(let k=0;k<pass.size;k++){const at=x+k-pass.left;if(at>=0&&at<columns)sum+=pass.weights?row[at*4+c]!*pass.weights[k]!:row[at*4+c]!;}
  out[x*4+c]=Math.round(pass.weights?sum:sum/pass.size);
 }
 return out;
}
/** 🧮️ A chain of passes down the columns, computed row by row on demand and kept until dropped. */
class Column{
 private readonly levels:Map<number,Float64Array>[];
 constructor(private readonly chain:readonly Pass[],private readonly width:number,private readonly source:(y:number)=>Float64Array|null){this.levels=chain.map(()=>new Map());}
 row(y:number,level=this.chain.length):Float64Array|null{
  if(level===0)return this.source(y);
  const cache=this.levels[level-1]!,held=cache.get(y);if(held)return held;
  const pass=this.chain[level-1]!,out=new Float64Array(this.width*4);
  for(let k=0;k<pass.size;k++){const row=this.row(y+k-pass.left,level-1);if(!row)continue;const weight=pass.weights?pass.weights[k]!:1;for(let at=0;at<out.length;at++)out[at]!+=row[at]!*weight;}
  for(let at=0;at<out.length;at++)out[at]=Math.round(pass.weights?out[at]!:out[at]!/pass.size);
  cache.set(y,out);return out;
 }
 drop(below:number):void{for(const cache of this.levels)for(const y of cache.keys())if(y<below)cache.delete(y);}
 get held():number{return this.levels.reduce((total,cache)=>total+cache.size,0);}
}
/** 🌀️ The scope filter fed rows in order and read rows in order. */
export class RollingFilter{
 private readonly input=new Map<number,Float64Array>();private readonly shadows=new Map<number,Float64Array>();
 private readonly content:Column;private readonly shadow:Column|null;private readonly across:readonly Pass[];private readonly shadowAcross:readonly Pass[];
 private readonly ahead:number;private readonly behind:number;
 constructor(private readonly width:number,private readonly effect:CompositeEffect){
  this.across=passes(effect.blur);this.content=new Column(this.across,width,y=>this.input.get(y)??null);
  const cast=effect.shadow;this.shadowAcross=cast?passes(cast.blur):[];this.shadow=cast?new Column(this.shadowAcross,width,y=>this.cast(y)):null;
  const right=(chain:readonly Pass[])=>chain.reduce((total,pass)=>total+pass.size-1-pass.left,0),left=(chain:readonly Pass[])=>chain.reduce((total,pass)=>total+pass.left,0),shift=cast?Math.floor(-cast.dy):0;
  this.ahead=right(this.across)+(cast?Math.max(0,right(this.shadowAcross)+shift+1):0);
  this.behind=left(this.across)+(cast?Math.max(0,left(this.shadowAcross)-shift):0);
 }
 /** 📏️ The last input row output row `y` needs. */
 needs(y:number):number{return y+this.ahead;}
 push(y:number,pixels:Uint8Array):void{
  let row=new Float64Array(this.width*4);
  for(let x=0;x<this.width;x++){const alpha=pixels[x*4+3]!;for(let c=0;c<3;c++)row[x*4+c]=pixels[x*4+c]!*alpha;row[x*4+3]=alpha*255;}
  for(const pass of this.across)row=alongRow(row,pass);
  this.input.set(y,row);
 }
 private cast(y:number):Float64Array{
  const held=this.shadows.get(y);if(held)return held;
  const{dx,dy,color}=this.effect.shadow!,rowShift=Math.floor(-dy),columnShift=Math.floor(-dx),fy=-dy-rowShift,fx=-dx-columnShift;
  const top=this.content.row(y+rowShift),bottom=this.content.row(y+rowShift+1),alphaAt=(row:Float64Array|null,x:number)=>row&&x>=0&&x<this.width?row[x*4+3]!:0;
  let row=new Float64Array(this.width*4);
  for(let x=0;x<this.width;x++){
   const left=x+columnShift,alpha=((alphaAt(top,left)*(1-fx)+alphaAt(top,left+1)*fx)*(1-fy)+(alphaAt(bottom,left)*(1-fx)+alphaAt(bottom,left+1)*fx)*fy)*color[3];
   for(let c=0;c<3;c++)row[x*4+c]=Math.round(color[c]!*alpha);row[x*4+3]=Math.round(alpha);
  }
  for(const pass of this.shadowAcross)row=alongRow(row,pass);
  this.shadows.set(y,row);return row;
 }
 /** 🖨️ Output row `y` as straight RGBA8, then forgets what only earlier rows needed. */
 row(y:number,out:Uint8Array,offset:number,first:number,count:number):void{
  const content=this.content.row(y),shadow=this.shadow?.row(y)??null;
  for(let at=0;at<count;at++){
   const x=(first+at)*4,under=shadow?1-(content?content[x+3]!:0)/UNIT:0,alpha=(content?content[x+3]!:0)+(under?shadow![x+3]!*under:0),to=offset+at*4;
   if(alpha>0){for(let c=0;c<3;c++)out[to+c]=Math.round(Math.min(1,((content?content[x+c]!:0)+(under?shadow![x+c]!*under:0))/alpha)*255);out[to+3]=Math.round(Math.min(1,alpha/UNIT)*255);}
  }
  const below=y+1-this.behind;this.content.drop(below);this.shadow?.drop(below);
  for(const key of this.input.keys())if(key<below)this.input.delete(key);for(const key of this.shadows.keys())if(key<below)this.shadows.delete(key);
 }
 /** 📊️ Rows held at this moment. */
 get held():number{return this.input.size+this.shadows.size+this.content.held+(this.shadow?.held??0);}
}

type Window={readonly left:number;readonly columns:number;readonly low:number;readonly high:number};
type Turn={items:number;work:RetainedWorkLedger|null;job:RasterSceneJob|null;held:number};
type Item={readonly node:RasterSceneNode}|{readonly stage:Stage;readonly groups:RasterSceneNode["groups"];readonly group:RasterSceneNode["groups"][number]};

/** 🎭️ One blurred scope kept across bands. */
class Stage{
 private readonly inner:Painter;private readonly filter:RollingFilter;private readonly spread:number;private next:number;private readonly columns:number;
 constructor(input:RasterSceneInput,nodes:readonly RasterSceneNode[],effect:CompositeEffect,private readonly parent:Window,private readonly rows:number,turn:Turn){
  this.spread=effectSpread(effect);const window={left:parent.left-this.spread,columns:parent.columns+2*this.spread,low:parent.low-this.spread,high:parent.high+this.spread};
  this.columns=window.columns;this.inner=new Painter(input,nodes,window,rows,turn);this.filter=new RollingFilter(window.columns,effect);this.next=window.low;
 }
 *band(top:number,count:number,turn:Turn):Generator<void,Uint8Array>{
  const high=this.parent.high+this.spread,need=Math.min(high,this.filter.needs(top+count-1)+1);
  while(this.next<need){
   const rows=Math.min(this.rows,high-this.next),pixels=yield*this.inner.band(this.next,rows,turn);
   for(let y=0;y<rows;y++)this.filter.push(this.next+y,pixels.subarray(y*this.columns*4,(y+1)*this.columns*4));
   this.next+=rows;turn.held=Math.max(turn.held,this.filter.held);
  }
  const out=new Uint8Array(this.parent.columns*count*4);
  for(let y=0;y<count;y++)this.filter.row(top+y,out,y*this.parent.columns*4,this.spread,this.parent.columns);
  return out;
 }
}

/** 🎨️ The nodes of one window: plain ones painted per band, each blurred run replaced by its stage's picture. */
class Painter{
 private readonly items:Item[]=[];
 constructor(private readonly input:RasterSceneInput,nodes:readonly RasterSceneNode[],private readonly window:Window,rows:number,turn:Turn){
  for(let at=0;at<nodes.length;){
   const node=nodes[at]!,depth=node.groups.findIndex(group=>group.effect);
   if(depth<0){this.items.push({node});at++;continue;}
   const group=node.groups[depth]!;let end=at;while(end<nodes.length&&nodes[end]!.groups[depth]?.id===group.id)end++;
   if(group.opacity>0)this.items.push({stage:new Stage(input,nodes.slice(at,end).map(member=>({...member,groups:member.groups.slice(depth+1)})),group.effect!,window,rows,turn),groups:node.groups.slice(0,depth),group});
   at=end;
  }
 }
 *band(top:number,rows:number,turn:Turn):Generator<void,Uint8Array>{
  const nodes:RasterSceneNode[]=[];let stages=0;
  for(const item of this.items){
   if("node" in item){nodes.push(item.node);continue;}
   const pixels=yield*item.stage.band(top,rows,turn);
   nodes.push({id:"\u0000stage:"+stages++,groups:item.groups,transform:[1,0,0,1,0,0],opacity:item.group.opacity,blendMode:item.group.blendMode,visible:true,content:{kind:"placed",image:{width:this.window.columns,height:rows,pixels},left:this.window.left,top}});
  }
  const job=new RasterSceneJob({...this.input,nodes,rows:[top,rows],columns:[this.window.left,this.window.columns]});turn.job=job;
  while(!job.advance(turn.items,turn.work!).done)yield;
  turn.job=null;return job.result().pixels;
 }
}

/** 🌀️ Paints the scene band by band; a band is taken before the next is painted, and cancelling stops between any two turns. */
export class RollingSceneJob{
 private readonly turn:Turn={items:1,work:null,job:null,held:0};private readonly run:Generator<void,void>;private band:{top:number;pixels:Uint8Array}|null=null;private finished=false;private cancelled=false;
 constructor(input:RasterSceneInput,bandRows:number){
  if(!Number.isSafeInteger(bandRows)||bandRows<1)throw new RangeError("Band rows must be a positive integer");
  const root=new Painter(input,input.nodes,{left:0,columns:input.width,low:0,high:input.height},bandRows,this.turn),self=this;
  this.run=(function*(){for(let top=0;top<input.height;top+=bandRows){const pixels=yield*root.band(top,Math.min(bandRows,input.height-top),self.turn);self.band={top,pixels};yield;}})();
 }
 advance(items:number,work:RetainedWorkLedger):{done:boolean;band:boolean}{
  if(this.cancelled)throw new DOMException("Rolling raster cancelled","AbortError");
  if(!this.band&&!this.finished){this.turn.items=items;this.turn.work=work;this.finished=this.run.next().done===true;}
  return{done:this.finished,band:this.band!==null};
 }
 take():{top:number;pixels:Uint8Array}|null{const band=this.band;this.band=null;return band;}
 /** 📊️ The most filter rows any stage has held. */
 get heldRows():number{return this.turn.held;}
 cancel():void{this.cancelled=true;this.turn.job?.cancel();this.band=null;}
}
