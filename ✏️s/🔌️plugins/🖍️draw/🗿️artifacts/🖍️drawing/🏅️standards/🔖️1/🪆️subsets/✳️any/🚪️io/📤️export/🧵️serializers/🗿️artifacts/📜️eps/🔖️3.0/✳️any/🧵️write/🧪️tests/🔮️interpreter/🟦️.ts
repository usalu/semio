/** 🔮️ Test-only interpreter of exactly the PostScript operators the EPS writer emits: it turns a file into painted paths and renders them as SVG. It is not an independent PostScript renderer. */
import sharp from "sharp";

export type Matrix=[number,number,number,number,number,number];
export type Segment={op:"M"|"L"|"C"|"Z";points:number[][]};
type Stroke={width:number;cap:number;join:number;miter:number;dash:number[];offset:number};
type Clip={path:Segment[];rule:string}|{outline:Segment[];matrix:Matrix;stroke:Stroke};
type Paint={rgb:number[]}|{pattern:{step:[number,number];matrix:Matrix;paints:Painted[]}};
export type Painted=({kind:"fill";path:Segment[];rule:string;paint:Paint}|{kind:"stroke";path:Segment[];matrix:Matrix;stroke:Stroke;paint:Paint}|{kind:"shading";matrix:Matrix;shading:any}|{kind:"image";matrix:Matrix;width:number;height:number;rgba:Uint8Array})&{clips:Clip[]};
type State={ctm:Matrix;rgb:number[];pattern:any;stroke:Stroke;path:Segment[];clips:Clip[];outline:boolean};
type Source={data:Uint8Array|null};
const identity:Matrix=[1,0,0,1,0,0];
export const multiply=(a:Matrix,b:Matrix):Matrix=>[a[0]*b[0]+a[2]*b[1],a[1]*b[0]+a[3]*b[1],a[0]*b[2]+a[2]*b[3],a[1]*b[2]+a[3]*b[3],a[0]*b[4]+a[2]*b[5]+a[4],a[1]*b[4]+a[3]*b[5]+a[5]];
const inverse=([a,b,c,d,e,f]:Matrix):Matrix=>{const det=a*d-b*c;return[d/det,-b/det,-c/det,a/det,(c*f-d*e)/det,(b*e-a*f)/det];};
const apply=(m:Matrix,[x,y]:number[])=>[m[0]*x!+m[2]*y!+m[4],m[1]*x!+m[3]*y!+m[5]];
const mapped=(m:Matrix,path:Segment[]):Segment[]=>path.map(segment=>({op:segment.op,points:segment.points.map(point=>apply(m,point))}));
const copy=(state:State):State=>({...state,ctm:[...state.ctm],path:[...state.path],clips:[...state.clips],stroke:{...state.stroke}});
const mark=Symbol("mark");
class Name{constructor(readonly value:string,readonly literal:boolean){}}
class Procedure{constructor(readonly body:unknown[]){}}

export function decodeAscii85(text:string):Uint8Array{
 const out:number[]=[];let group:number[]=[];
 const flush=()=>{const count=group.length;if(!count)return;if(count===1)throw Error("truncated ASCII85 group");while(group.length<5)group.push(84);let value=0;for(const digit of group)value=value*85+digit;if(value>0xffffffff)throw Error("ASCII85 overflow");for(let at=0;at<count-1;at++)out.push(Math.floor(value/256**(3-at))%256);group=[];};
 for(const char of text){if(/\s/.test(char))continue;if(char==="z"&&!group.length){out.push(0,0,0,0);continue;}const digit=char.charCodeAt(0)-33;if(digit<0||digit>84)throw Error("invalid ASCII85 "+char);group.push(digit);if(group.length===5)flush();}
 flush();return Uint8Array.from(out);
}

export function decodeRunLength(data:Uint8Array):Uint8Array{
 const out:number[]=[];
 for(let at=0;at<data.length;){const length=data[at++]!;if(length===128){if(at!==data.length)throw Error("bytes after the RunLength end");return Uint8Array.from(out);}if(length<128){if(at+length+1>data.length)throw Error("short literal run");for(let index=0;index<=length;index++)out.push(data[at++]!);}else{if(at>=data.length)throw Error("short repeat run");const value=data[at++]!;for(let index=0;index<257-length;index++)out.push(value);}}
 throw Error("missing RunLength end");
}

export function interpret(file:string):{width:number;height:number;paints:Painted[]}{
 const box=/^%%HiResBoundingBox: 0 0 (\S+) (\S+)$/m.exec(file);if(!box)throw Error("no bounding box");
 let at=0;
 const token=():unknown=>{
  for(;;){while(at<file.length&&/\s/.test(file[at]!))at++;if(file[at]!=="%")break;while(at<file.length&&file[at]!=="\n")at++;}
  if(at>=file.length)return undefined;
  const pair=file.slice(at,at+2);
  if(pair==="<<"||pair===">>"){at+=2;return new Name(pair,false);}
  if("[]{}".includes(file[at]!))return new Name(file[at++]!,false);
  const start=at;if(file[at]==="/")at++;while(at<file.length&&!/[\s\[\]{}<>\/%]/.test(file[at]!))at++;
  const word=file.slice(start,at);
  if(word.startsWith("/"))return new Name(word.slice(1),true);
  return /^-?\d+(\.\d+)?$/.test(word)?Number(word):new Name(word,false);
 };
 const read=(source:Source):Uint8Array=>{if(source.data===null){const end=file.indexOf("~>",at);if(end<0)throw Error("missing ASCII85 end");source.data=decodeAscii85(file.slice(at,end));at=end+2;}return source.data;};
 const operands:any[]=[],dictionaries:Map<string,unknown>[]=[],saved:{state:State;dictionaries:number;stack:State[]}[]=[];
 let state:State={ctm:identity,rgb:[0,0,0],pattern:null,stroke:{width:1,cap:0,join:0,miter:10,dash:[],offset:0},path:[],clips:[],outline:false},stack:State[]=[],paints:Painted[]=[];
 const pop=():any=>{if(!operands.length)throw Error("stack underflow");return operands.pop();};
 const number=():number=>{const value=pop();if(typeof value!=="number"||!Number.isFinite(value))throw Error("number expected");return value;};
 const point=()=>{const y=number(),x=number();return apply(state.ctm,[x,y]);};
 const current=()=>{if(!state.path.length)throw Error("nocurrentpoint");};
 const rectangle=()=>{const h=number(),w=number(),y=number(),x=number();return mapped(state.ctm,[{op:"M",points:[[x,y]]},{op:"L",points:[[x+w,y]]},{op:"L",points:[[x+w,y+h]]},{op:"L",points:[[x,y+h]]},{op:"Z",points:[]}]);};
 const user=()=>mapped(inverse(state.ctm),state.path);
 const paintNow=():Paint=>{
  if(!state.pattern)return{rgb:state.rgb};
  const{dictionary,matrix}=state.pattern,outer={state,paints,stack};
  state={...copy(state),ctm:matrix,pattern:null,clips:[],path:[]};stack=[];paints=[];
  operands.push(dictionary);run(dictionary.get("PaintProc").body);
  const inner=paints;({state,paints,stack}=outer);
  return{pattern:{step:[dictionary.get("XStep"),dictionary.get("YStep")],matrix,paints:inner}};
 };
 const fill=(rule:string)=>{const paint=paintNow();paints.push({kind:"fill",path:state.path,rule,paint,clips:[...state.clips]});state.path=[];state.outline=false;};
 const clip=(rule:string)=>{state.clips=[...state.clips,state.outline?{outline:user(),matrix:state.ctm,stroke:{...state.stroke}}:{path:state.path,rule}];};
 const image=(dictionary:Map<string,any>)=>{
  const width=dictionary.get("Width"),height=dictionary.get("Height"),planes=(dictionary.get("DataSource") as Source[]).map(read),type=dictionary.get("ImageType"),key=dictionary.get("MaskColor") as number[]|undefined;
  if(dictionary.get("BitsPerComponent")!==8||String(dictionary.get("Decode"))!=="0,1,0,1,0,1"||String(dictionary.get("ImageMatrix"))!==`${width},0,0,${height},0,0`)throw Error("unexpected image dictionary");
  if(dictionary.get("MultipleDataSources")!==true||planes.length!==3||planes.some(plane=>plane.length!==width*height))throw Error(`image needs three planes of ${width*height} bytes, holds ${planes.map(plane=>plane.length)}`);
  if((type===4)!==!!key)throw Error("mask colour and image type disagree");
  const rgba=new Uint8Array(width*height*4);
  for(let index=0;index<width*height;index++){const rgb=planes.map(plane=>plane[index]!);rgba.set(rgb,index*4);rgba[index*4+3]=key&&rgb.every((value,channel)=>value===key[channel])?0:255;}
  paints.push({kind:"image",matrix:state.ctm,width,height,rgba,clips:[...state.clips]});
 };
 const operators:Record<string,()=>void>={
  "[":()=>operands.push(mark),"<<":()=>operands.push(mark),
  "]":()=>{const from=operands.lastIndexOf(mark);operands.push(operands.splice(from).slice(1));},
  ">>":()=>{const from=operands.lastIndexOf(mark),items=operands.splice(from).slice(1),dictionary=new Map<string,unknown>();for(let index=0;index<items.length;index+=2)dictionary.set((items[index] as Name).value,items[index+1]);operands.push(dictionary);},
  true:()=>operands.push(true),false:()=>operands.push(false),
  save:()=>{saved.push({state:copy(state),dictionaries:dictionaries.length,stack:[...stack]});operands.push("save");},
  restore:()=>{if(pop()!=="save")throw Error("invalidrestore");const top=saved.pop()!;if(dictionaries.length!==top.dictionaries)throw Error("dictionary stack left dirty");if(stack.length!==top.stack.length)throw Error("unbalanced gsave");({state,stack}=top);},
  dict:()=>{number();operands.push(new Map());},begin:()=>{dictionaries.push(pop());},end:()=>{if(!dictionaries.pop())throw Error("dictstackunderflow");},
  def:()=>{const value=pop(),name=pop() as Name;dictionaries.at(-1)!.set(name.value,value);},
  exch:()=>{const a=pop(),b=pop();operands.push(a,b);},
  dup:()=>{const a=pop();operands.push(a,a);},
  pop:()=>{pop();},
  gsave:()=>{stack.push(copy(state));},grestore:()=>{const top=stack.pop();if(!top)throw Error("unbalanced grestore");state=top;},
  concat:()=>{state.ctm=multiply(state.ctm,pop());},
  translate:()=>{const y=number(),x=number();state.ctm=multiply(state.ctm,[1,0,0,1,x,y]);},
  scale:()=>{const y=number(),x=number();state.ctm=multiply(state.ctm,[x,0,0,y,0,0]);},
  rectclip:()=>{state.clips=[...state.clips,{path:rectangle(),rule:"nonzero"}];state.path=[];},
  newpath:()=>{state.path=[];state.outline=false;},
  moveto:()=>{state.path.push({op:"M",points:[point()]});},
  lineto:()=>{current();state.path.push({op:"L",points:[point()]});},
  curveto:()=>{current();const c=point(),b=point(),a=point();state.path.push({op:"C",points:[a,b,c]});},
  closepath:()=>{state.path.push({op:"Z",points:[]});},
  setrgbcolor:()=>{const b=number(),g=number(),r=number();state.rgb=[r,g,b];state.pattern=null;},
  setcolorspace:()=>{if((pop() as Name).value!=="DeviceRGB")throw Error("unexpected colour space");state.pattern=null;},
  setlinewidth:()=>{state.stroke.width=number();},setlinecap:()=>{state.stroke.cap=number();},setlinejoin:()=>{state.stroke.join=number();},
  setmiterlimit:()=>{const value=number();if(value<1)throw Error("rangecheck");state.stroke.miter=value;},
  setdash:()=>{const offset=number(),dash=pop() as number[];if(dash.some(value=>value<0)||dash.length&&dash.every(value=>value===0))throw Error("rangecheck");state.stroke.offset=offset;state.stroke.dash=dash;},
  fill:()=>fill("nonzero"),eofill:()=>fill("evenodd"),
  stroke:()=>{const paint=paintNow();paints.push({kind:"stroke",path:user(),matrix:state.ctm,stroke:{...state.stroke},paint,clips:[...state.clips]});state.path=[];},
  strokepath:()=>{current();state.outline=true;},
  clip:()=>clip("nonzero"),eoclip:()=>clip("evenodd"),
  shfill:()=>{paints.push({kind:"shading",matrix:state.ctm,shading:pop(),clips:[...state.clips]});},
  makepattern:()=>{const matrix=pop() as Matrix,dictionary=pop();operands.push({dictionary,matrix:multiply(state.ctm,matrix)});},
  setpattern:()=>{state.pattern=pop();},
  currentfile:()=>{operands.push("currentfile");},
  filter:()=>{const name=pop() as Name,from=pop();if(name.value==="ASCII85Decode"&&from==="currentfile")operands.push({data:null});else if(name.value==="ReusableStreamDecode"){if(file[at]==="\n")at++;read(from as Source);operands.push(from);}else if(name.value==="RunLengthDecode")operands.push({data:decodeRunLength(read(from as Source))});else throw Error("unexpected filter");},
  setfileposition:()=>{number();pop();},
  image:()=>image(pop()),
  closefile:()=>{const source=pop() as Source;if(source.data===null)throw Error("closefile before the data was read");source.data=null;},
 };
 const execute=(item:unknown):void=>{
  if(!(item instanceof Name)||item.literal){operands.push(item);return;}
  const operator=operators[item.value];if(operator){operator();return;}
  for(let index=dictionaries.length-1;index>=0;index--)if(dictionaries[index]!.has(item.value)){operands.push(dictionaries[index]!.get(item.value));return;}
  throw Error("undefined in this interpreter: "+item.value);
 };
 const run=(body:unknown[])=>{for(const item of body)execute(item);};
 const opens=(item:unknown)=>item instanceof Name&&!item.literal&&item.value==="{";
 const gather=():Procedure=>{const body:unknown[]=[];for(;;){const item=token();if(item===undefined)throw Error("open procedure");if(item instanceof Name&&!item.literal&&item.value==="}")return new Procedure(body);body.push(opens(item)?gather():item);}};
 for(let item=token();item!==undefined;item=token()){if(opens(item))operands.push(gather());else execute(item);}
 if(operands.length||dictionaries.length||stack.length||saved.length)throw Error("state left dirty");
 return{width:Number(box[1]),height:Number(box[2]),paints};
}

const d=(path:Segment[])=>path.map(segment=>segment.op+segment.points.map(point=>point.join(" ")).join(" ")).join("");
const colour=(rgb:number[])=>`rgb(${rgb.map(value=>Math.round(value*255)).join(",")})`;
const strokeAttributes=(stroke:Stroke)=>`stroke-width="${stroke.width}" stroke-linecap="${["butt","round","square"][stroke.cap]}" stroke-linejoin="${["miter","round","bevel"][stroke.join]}" stroke-miterlimit="${stroke.miter}"${stroke.dash.length?` stroke-dasharray="${stroke.dash.join(" ")}" stroke-dashoffset="${stroke.offset}"`:""}`;

/** 🖼️ Renders the painted paths through librsvg, `zoom` pixels per point, over white paper. */
export async function render(page:{width:number;height:number;paints:Painted[]},zoom:number):Promise<{data:Buffer;width:number;height:number}>{
 const{width,height}=page,flip:Matrix=[1,0,0,-1,0,height],definitions:string[]=[];let next=0;
 const matrix=(m:Matrix)=>`matrix(${m.join(" ")})`;
 const shade=(shading:Map<string,any>,m:Matrix):string=>{
  if(shading.get("ShadingType")===4){const data=shading.get("DataSource") as number[];if(data.length!==18||data[0]||data[6]||data[12])throw Error("unexpected mesh");const points=[0,6,12].map(from=>apply(m,[data[from+1]!,data[from+2]!]).join(",")).join(" ");return`<polygon points="${points}" fill="${colour(data.slice(3,6))}" shape-rendering="crispEdges"/>`;}
  const functions=shading.get("Function").get("Functions") as Map<string,any>[],bounds=shading.get("Function").get("Bounds") as number[],edges=[0,...bounds,1];
  if(bounds.length!==functions.length-1||shading.get("Function").get("Encode").length!==functions.length*2)throw Error("inconsistent stitching function");
  const stops=functions.map((piece,index)=>`<stop offset="${edges[index]}" stop-color="${colour(piece.get("C0"))}"/><stop offset="${edges[index+1]}" stop-color="${colour(piece.get("C1"))}"/>`).join("");
  const id="g"+next++,c=shading.get("Coords") as number[],common=`id="${id}" gradientUnits="userSpaceOnUse" gradientTransform="${matrix(m)}"`;
  definitions.push(shading.get("ShadingType")===2?`<linearGradient ${common} x1="${c[0]}" y1="${c[1]}" x2="${c[2]}" y2="${c[3]}">${stops}</linearGradient>`:`<radialGradient ${common} fx="${c[0]}" fy="${c[1]}" cx="${c[3]}" cy="${c[4]}" r="${c[5]}">${stops}</radialGradient>`);
  return`<rect width="${width}" height="${height}" fill="url(#${id})"/>`;
 };
 const element=async(painted:Painted,view:Matrix,clipped:boolean):Promise<string>=>{
  let body="";
  if(painted.kind==="image"){const png=await sharp(Buffer.from(painted.rgba),{raw:{width:painted.width,height:painted.height,channels:4}}).png().toBuffer();body=`<image width="1" height="1" preserveAspectRatio="none" image-rendering="optimizeSpeed" transform="${matrix(multiply(view,painted.matrix))}" href="data:image/png;base64,${png.toString("base64")}"/>`;}
  else if(painted.kind==="shading")body=shade(painted.shading,multiply(view,painted.matrix));
  else{
   const own=painted.kind==="stroke"?multiply(view,painted.matrix):identity;let paint:string;
   if("rgb" in painted.paint)paint=colour(painted.paint.rgb);
   else{const{step,matrix:m,paints}=painted.paint.pattern,id="p"+next++,inner=await Promise.all(paints.map(item=>element(item,inverse(m),false)));definitions.push(`<pattern id="${id}" patternUnits="userSpaceOnUse" width="${step[0]}" height="${step[1]}" patternTransform="${matrix(multiply(inverse(own),multiply(view,m)))}">${inner.join("")}</pattern>`);paint=`url(#${id})`;}
   body=painted.kind==="fill"?`<path d="${d(mapped(view,painted.path))}" fill="${paint}" fill-rule="${painted.rule}"/>`:`<path d="${d(painted.path)}" transform="${matrix(own)}" fill="none" stroke="${paint}" ${strokeAttributes(painted.stroke)}/>`;
  }
  if(clipped)for(const clip of [...painted.clips].reverse()){
   const id="c"+next++,shape="path" in clip?`<path d="${d(mapped(view,clip.path))}" fill="#fff" fill-rule="${clip.rule}"/>`:`<path d="${d(clip.outline)}" transform="${matrix(multiply(view,clip.matrix))}" fill="none" stroke="#fff" ${strokeAttributes(clip.stroke)}/>`;
   definitions.push(`<mask id="${id}" maskUnits="userSpaceOnUse" x="0" y="0" width="${width}" height="${height}">${shape}</mask>`);body=`<g mask="url(#${id})">${body}</g>`;
  }
  return body;
 };
 const body:string[]=[];for(const item of page.paints)body.push(await element(item,flip,true));
 const svg=`<svg xmlns="http://www.w3.org/2000/svg" width="${width*zoom}" height="${height*zoom}" viewBox="0 0 ${width} ${height}"><defs>${definitions.join("")}</defs>${body.join("")}</svg>`;
 const{data,info}=await sharp(Buffer.from(svg)).flatten({background:"#fff"}).ensureAlpha().raw().toBuffer({resolveWithObject:true});
 return{data,width:info.width,height:info.height};
}
