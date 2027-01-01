import {base64StandardDecode} from "@semio-tech/framework/io/base64";
import {admitPicture,assetName,probePicture} from "../../../../../../../../🧬️schema/🖼️picture-pixels/🟦️.ts";
import {DrawingAssetsOwner} from '../../../../../../../../🧬️schema/🟦️.ts';
import {drawingFontFamilyFromCatalog,drawingFontHasFace} from "../../../../../../../../🧬️schema/📝️text/🔤️family/🟦️.ts";
/** 📄️ Incrementally construct an editable SVG hierarchy; what Draw cannot represent is left out and counted. */
import type {DrawingSnapshot} from "../../../../../../../../🧬️schema/📸️snapshot/🟦️.ts";
import {binary64} from "@semio-tech/framework/value/ieee754";
import {drawingPathFromGeometry,type DrawingAttributes,type DrawingColor,type DrawingFill,type DrawingImageAsset,type DrawingLayerNode,type PathGeometrySegment} from "../../../../../../../../🧬️schema/🟦️.ts";
import {parseStrokeCap,parseStrokeJoin} from "../../../../../../../../🧬️schema/🖊️stroke/🟦️.ts";
import {canonicalCompositing,MAX_EFFECT_BLUR,MAX_SHADOW_OFFSET,type DrawingCompositing,type DrawingMaskMode} from "../../../../../../../../🧬️schema/✨️compositing/🟦️.ts";
import {parseFillRule} from "../../../../../../../../🧬️schema/🎨️fill/🌀️rule/🟦️.ts";
import {drawingMatrixToTransform,drawingTransformToMatrix,drawingTransformToWords} from "../../../../../../../../🧬️schema/🧮️geometry/↗️affine/🟦️.ts";
import {multiply,segmentBounds,type Matrix,type Point} from "../../../../../../../../🧬️schema/🧮️geometry/🟦️.ts";
import {EditableSvgPathCursor} from "../🛤️path/🧵️cursor.ts";
import {parseEditableSvgTransform} from "../↗️transform/🟦️.ts";
import {admitSvgSource,SVG_IMPORT_LIMITS} from "./🧾️source/🟦️.ts";
import {svgColor,svgDeclaredStyle,svgFraction,svgLength,svgNumber,svgStylesheet,type SvgRule,type SvgStyle} from "./🎨️style/🟦️.ts";
import type {SvgDropped,SvgDroppedKind} from "./📢️report/🟦️.ts";
import {canonicalTextTypography} from "../../../../../../../../🧬️schema/📝️text/📐️typography/🟦️.ts";
import {drawingWordNumbers,drawingWordsOf} from "../../../../../../../../🧬️schema/🔢️words/🟦️.ts";
type Layer=DrawingLayerNode&{id:string;children?:Layer[]};
type Pending={element:Element;style:SvgStyle;id:string;parent:Layer[];depth:number;viewport:readonly[number,number];uses:readonly Element[];used?:{width:string|undefined;height:string|undefined};wrapped?:number;clip?:boolean;source?:{mode:DrawingMaskMode;matrix:Matrix};resume?:()=>void};
/** 🎁️ Drops a root layer that only wraps one group, folding its transform into that group, so one ungroup reaches the shapes; a group without a name takes the root's. */
function unwrapLoneGroup(layers:Layer[],anonymous:ReadonlySet<string>){
  const root=layers[0];
  if(layers.length!==1||root?.kind!=="group"||root.children!.length!==1||!root.visible||root.isolation||root.blendMode!=="normal"||drawingWordNumbers(root.opacity)!==1||root.attributes.compositing)return;
  const child=root.children![0]!;if(child.kind!=="group")return;
  const numbers=(layer:Layer)=>drawingTransformToMatrix(drawingWordNumbers(layer.transform) as Parameters<typeof drawingTransformToMatrix>[0]);
  const matrix=numbers(root);
  if(matrix.some((value,at)=>value!==[1,0,0,1,0,0][at]))child.transform=drawingTransformToWords(drawingMatrixToTransform(multiply(matrix,numbers(child))));
  if(anonymous.has(child.id))child.name=root.name;
  layers[0]=child;
}
export interface SvgImportProgress {readonly completed:number;readonly pending:number;readonly done:boolean}
const inherited=["fill","fill-rule","fill-opacity","stroke","stroke-width","stroke-opacity","stroke-linecap","stroke-linejoin","stroke-dasharray","stroke-dashoffset","stroke-miterlimit","clip-rule","visibility","font-size","font-family","font-weight","font-style","letter-spacing","word-spacing","text-anchor","color","marker","marker-start","marker-mid","marker-end","paint-order"];
const skipped=new Set(["title","desc","metadata","defs","linearGradient","radialGradient","stop","style","clipPath","mask","filter","pattern","marker","symbol","view","cursor","color-profile","font","font-face"]);
const animations=new Set(["animate","animateMotion","animateTransform","set"]);
const shapes=new Set(["path","rect","circle","ellipse","line","polyline","polygon"]);
type Report=(kind:SvgDroppedKind)=>void;
const elements=(element:Element)=>Array.from(element.childNodes).filter(node=>node.nodeType===1) as Element[];
const foreign=(element:Element)=>{const namespace=element.namespaceURI;if(namespace)return namespace!=="http://www.w3.org/2000/svg";if(element.ownerDocument?.documentElement?.namespaceURI==="http://www.w3.org/2000/svg")return true;return element.tagName.includes(":");};
const svgTarget=(ids:ReadonlyMap<string,Element>,id:string)=>{const element=ids.get(id);return element&&!foreign(element)?element:undefined;};
const reference=(element:Element)=>(element.getAttribute("href")??element.getAttributeNS("http://www.w3.org/1999/xlink","href")??"").trim();
const drawable=(element:Element)=>elements(element).filter(child=>!foreign(child)&&!["title","desc","metadata"].includes(child.localName)&&!animations.has(child.localName));
/** 🫥️ The style without its paint-server references, which `painted` resolves once the geometry is known. */
function tileState(style:SvgStyle,parent:readonly [boolean,boolean]):[boolean,boolean] {const visibility=style.visibility?.toLowerCase(),display=style.display?.toLowerCase();return [visibility==="hidden"||visibility==="collapse"?false:visibility==="visible"||visibility==="initial"?true:parent[0],display==="none"?false:display==="inherit"?parent[1]:true];}
function tileParentState(element:Element,rules:readonly SvgRule[]):[boolean,boolean] {const ancestors:Element[]=[];for(let node=element.parentElement;node;node=node.parentElement)ancestors.push(node);let state:[boolean,boolean]=[true,true];for(const node of ancestors.reverse())state=tileState(svgDeclaredStyle(node,rules),state);return state;}
const unreferenced=(style:SvgStyle):SvgStyle=>({...style,...(style.fill!==undefined&&/^url\(/i.test(style.fill)?{fill:"none"}:{}),...(style.stroke!==undefined&&/^url\(/i.test(style.stroke)?{stroke:"none"}:{})});
const exactConic=(element:Element)=>element.localName==="pattern"&&element.hasAttribute("data-semio-conic");
const words=(rgba:readonly [number,number,number,number]):DrawingColor=>[binary64(rgba[0]),binary64(rgba[1]),binary64(rgba[2]),binary64(rgba[3])];
const solid=(rgba:readonly [number,number,number,number]):DrawingFill=>({kind:"solid",color:words(rgba)});
/** 🪢️ The computed style: inherited properties, the element's own declarations, and every value brought to a form Draw can hold. */
function computed(element:Element,parent:SvgStyle,rules:readonly SvgRule[],viewport:readonly[number,number],report:Report):SvgStyle {
  const style:SvgStyle={};for(const key of inherited)if(parent[key]!==undefined)style[key]=parent[key]!;
  for(const [key,value] of Object.entries(svgDeclaredStyle(element,rules))){
    const keyword=value.toLowerCase();if(key==="white-space"&&(keyword==="initial"||keyword==="inherit"||keyword==="unset"))style[key]=keyword==="initial"?"normal":"inherit";else if(key==="overflow"&&(keyword==="initial"||keyword==="unset"))style[key]="visible";else if(keyword==="initial"||keyword==="unset"&&!inherited.includes(key))delete style[key];else if(keyword==="inherit"||keyword==="unset"){if(parent[key]!==undefined)style[key]=parent[key]!;else delete style[key];}else style[key]=value;
  }
  style.overflow??=element.localName==="svg"||element.localName==="symbol"?"hidden":"visible";
  const diagonal=Math.hypot(viewport[0],viewport[1])/Math.SQRT2;
  const size=Number(parent["font-size"]??16);
  const refuse=(key:string)=>{delete style[key];if(parent[key]!==undefined&&inherited.includes(key))style[key]=parent[key]!;report("style");};
  if(style["font-size"]!==undefined&&style["font-size"]!==parent["font-size"]){const value=svgLength(style["font-size"]!,size,size);if(value===undefined||value<0)refuse("font-size");else style["font-size"]=String(value);}
  const measure=(key:string,valid:(value:number)=>boolean)=>{if(style[key]===undefined)return;const value=svgLength(style[key]!,diagonal,Number(style["font-size"]??16));if(value===undefined||!valid(value))refuse(key);else style[key]=String(value);};
  if(style["letter-spacing"]==="normal")style["letter-spacing"]="0";else measure("letter-spacing",()=>true);
  measure("stroke-width",value=>value>=0);
  measure("stroke-dashoffset",()=>true);
  measure("stroke-miterlimit",value=>value>=1&&value<=1000);
  if(style["stroke-dasharray"]!==undefined&&style["stroke-dasharray"]!=="none"){
    const dashes=style["stroke-dasharray"]!.trim().split(/[\s,]+/).map(v=>svgLength(v,diagonal,Number(style["font-size"]??16)));
    if(dashes.some(v=>v===undefined||v<0))refuse("stroke-dasharray");else style["stroke-dasharray"]=dashes.some(v=>v!>0)?dashes.join(" "):"none";
  }
  for(const key of ["opacity","fill-opacity","stroke-opacity"])if(style[key]!==undefined){const value=svgFraction(style[key]!);if(value===undefined)refuse(key);else style[key]=String(value);}
  if(style["stroke-linecap"]!==undefined&&!["butt","round","square"].includes(style["stroke-linecap"]!))refuse("stroke-linecap");
  if(style["stroke-linejoin"]!==undefined&&!["miter","round","bevel"].includes(style["stroke-linejoin"]!))refuse("stroke-linejoin");
  if(style["fill-rule"]!==undefined&&!["nonzero","evenodd"].includes(style["fill-rule"]!))refuse("fill-rule");
  if(style.color!==undefined&&svgColor(style.color)===undefined)refuse("color");
  return style;
}
const blends:Record<string,string>={normal:"normal",multiply:"multiply",screen:"screen",overlay:"overlay",darken:"darken",lighten:"lighten","color-dodge":"colorDodge","color-burn":"colorBurn","hard-light":"hardLight","soft-light":"softLight",difference:"difference",exclusion:"exclusion",hue:"hue",saturation:"saturation",color:"color",luminosity:"luminosity"};
type Paint={color:[number,number,number,number]}|{url:string;fallback:[number,number,number,number]|undefined}|undefined;
/** 🖌️ A paint value: nothing, a colour, or a local paint server with its optional fallback colour. */
function paint(source:string,style:SvgStyle,alpha:number,report:Report):Paint {
  if(source==="none")return;
  const url=/^url\(\s*(["']?)([^"')]*)\1\s*\)\s*([\s\S]*)$/i.exec(source);
  const plain=(value:string)=>{if(value==="none"||!value)return undefined;const color=svgColor(value.toLowerCase()==="currentcolor"?style.color??"black":value,alpha);if(!color)report("style");return color;};
  if(url){if(!url[2]!.startsWith("#")){report("external-reference");const color=plain(url[3]!);return color&&{color};}return {url:url[2]!.slice(1),fallback:plain(url[3]!)};}
  const color=plain(source);return {color:color??[0,0,0,alpha]};
}
type Rgba=[number,number,number,number];
function strokeOf(style:SvgStyle,color:ReturnType<typeof words>) {
  const cap=style["stroke-linecap"]??"butt",join=style["stroke-linejoin"]??"miter";
  const dash=style["stroke-dasharray"]&&style["stroke-dasharray"]!=="none"?style["stroke-dasharray"]!.split(" ").map(Number):undefined;
  const miterLimit=Number(style["stroke-miterlimit"]??4),dashOffset=Number(style["stroke-dashoffset"]??0);
  return {...(miterLimit!==4?{miterLimit:binary64(miterLimit)}:{}),...(dashOffset!==0?{dashOffset:binary64(dashOffset)}:{}),color,width:binary64(Number(style["stroke-width"]??1)),cap:parseStrokeCap(cap),join:parseStrokeJoin(join),...(dash?{dash:dash.map(binary64)}:{})};
}
function attributes(style:SvgStyle,report:Report):DrawingAttributes{
  const result:DrawingAttributes={fillRule:parseFillRule(style["fill-rule"]??"nonzero")};
  const fill=paint(style.fill??"black",style,Number(style["fill-opacity"]??1),report);
  if(fill&&"color" in fill)result.fill=solid(fill.color);
  const line=style.stroke===undefined?undefined:paint(style.stroke,style,Number(style["stroke-opacity"]??1),report);
  if(line&&"color" in line)result.stroke=strokeOf(style,words(line.color));
  return result;
}
type Extent=(key:string,axis:0|1|2,fallback?:number)=>number;
const localReference=(value:string)=>/^url\(\s*["']?#([^"')]*)["']?\s*\)/.exec(value)?.[1]?.trim();
/** ✂️ The clip path and mask an element names, outermost first; what Draw cannot mask with is counted. */
function masks(style:SvgStyle,{ids,rules,report}:Definitions,uses:readonly Element[],top:boolean):{element:Element;mode:DrawingMaskMode}[] {
  const found:{element:Element;mode:DrawingMaskMode}[]=[];
  for(const [key,tag,units] of [["clip-path","clipPath","clipPathUnits"],["mask","mask","maskContentUnits"]] as const){
    const value=style[key];if(value===undefined||value==="none")continue;
    const element=svgTarget(ids,localReference(value)??"");
    if(top||!element||element.localName!==tag||uses.includes(element)||element.getAttribute(units)==="objectBoundingBox"||tag==="clipPath"&&svgDeclaredStyle(element,rules)["clip-path"]!==undefined){report(key);continue;}
    found.push({element,mode:tag==="clipPath"?"clip":svgDeclaredStyle(element,rules)["mask-type"]==="alpha"?"alpha":"luminance"});
  }
  return found;
}
/** ✨️ The blur and drop shadow a filter states; a filter doing anything else is counted, never guessed. */
function effects(value:string,definitions:Definitions):DrawingCompositing {
  const element=svgTarget(definitions.ids,localReference(value)??""),chain=element?.localName==="filter"?filterChain(element,definitions):undefined;
  if(!chain){definitions.report("filter");return {};}
  const bounded:DrawingCompositing={};
  if(chain.blur!==undefined)bounded.blur=Math.min(chain.blur,MAX_EFFECT_BLUR);
  const offset=(value:number)=>Math.min(Math.max(value,-MAX_SHADOW_OFFSET),MAX_SHADOW_OFFSET);
  if(chain.shadow)bounded.shadow={dx:offset(chain.shadow.dx),dy:offset(chain.shadow.dy),blur:Math.min(chain.shadow.blur,MAX_EFFECT_BLUR),color:chain.shadow.color};
  if(bounded.blur!==chain.blur||bounded.shadow&&(bounded.shadow.dx!==chain.shadow!.dx||bounded.shadow.dy!==chain.shadow!.dy||bounded.shadow.blur!==chain.shadow!.blur))definitions.report("filter");
  return bounded;
}
/** ⛓️ A blur, a drop shadow, or the offset, blur and merge chain that design tools write for one. */
function filterChain(filter:Element,{rules}:Definitions):DrawingCompositing|undefined {
  if(filter.getAttribute("primitiveUnits")==="objectBoundingBox")return;
  const found:Record<string,Element[]>={feGaussianBlur:[],feDropShadow:[],feOffset:[],feColorMatrix:[],feFlood:[]};let merged=false,alpha=false;
  for(const primitive of elements(filter)){
    const tag=primitive.localName;if(foreign(primitive)||tag==="title"||tag==="desc")continue;
    alpha||=primitive.getAttribute("in")==="SourceAlpha";
    if(found[tag])found[tag]!.push(primitive);
    else if(tag==="feMerge"||tag==="feBlend")merged=true;
    else if(tag!=="feComposite"||primitive.getAttribute("operator")==="arithmetic")return;
  }
  const {feGaussianBlur:blurs,feDropShadow:drops,feOffset:offsets,feColorMatrix:matrices,feFlood:floods}=found as Record<"feGaussianBlur"|"feDropShadow"|"feOffset"|"feColorMatrix"|"feFlood",Element[]>;
  if(blurs.length>(offsets.length?2:1)||drops.length+offsets.length>1)return;
  const list=(source:string)=>source.trim().split(/[\s,]+/).map(svgNumber);
  const number=(element:Element,key:string,fallback:number)=>{const source=element.getAttribute(key);return source===null?fallback:svgNumber(source.trim());};
  const deviation=(element:Element,fallback:number)=>{const source=element.getAttribute("stdDeviation");if(source===null)return fallback;const [x,y=x,...rest]=list(source);return x!==undefined&&x===y&&!rest.length&&x>=0?x:undefined;};
  const flood=(element:Element)=>{const style=svgDeclaredStyle(element,rules),source=style["flood-color"]??"black";return svgColor(source.toLowerCase()==="currentcolor"?style.color??"black":source,svgFraction(style["flood-opacity"]??"1")??1);};
  const tint=floods.map(flood).filter(color=>color&&color[3]>0).at(-1);
  if(!offsets.length){
    if(matrices.length||tint&&!drops.length)return;
    const result:DrawingCompositing={};
    if(blurs[0]){const blur=deviation(blurs[0],0);if(blur===undefined||blurs[0].getAttribute("in")==="SourceAlpha")return;result.blur=blur;}
    if(drops[0]){const dx=number(drops[0],"dx",2),dy=number(drops[0],"dy",2),blur=deviation(drops[0],2),color=flood(drops[0]);if(dx===undefined||dy===undefined||blur===undefined||!color)return;result.shadow={dx,dy,blur,color};}
    return result.blur===undefined&&!result.shadow?undefined:result;
  }
  if(!merged)return;
  let color:[number,number,number,number]|undefined;
  for(const matrix of matrices){
    const values=list(matrix.getAttribute("values")??"");
    if(values.length!==20||values.some(value=>value===undefined))return;
    if(values[18]!>1)continue;
    const next=[values[4]!,values[9]!,values[14]!,values[18]!] as [number,number,number,number];
    if(![0,1,2,3,5,6,7,8,10,11,12,13,15,16,17,19].every(at=>values[at]===0)||!next.every(value=>value>=0&&value<=1))return;
    color=next;
  }
  color??=tint??(alpha?[0,0,0,1]:undefined);
  let object:number|undefined;
  if(blurs.length===2){
    const own=blurs[0]!,source=own.getAttribute("in"),result=own.getAttribute("result");
    if(!result||source!==null&&source!=="SourceGraphic"||!matrices.some(matrix=>matrix.getAttribute("in")===result)||!elements(filter).some(primitive=>primitive.localName==="feMerge"&&elements(primitive).some(node=>node.getAttribute("in")===result)))return;
    object=deviation(own,0);if(object===undefined)return;
  }
  const soft=blurs.at(-1),dx=number(offsets[0]!,"dx",0),dy=number(offsets[0]!,"dy",0),blur=soft?deviation(soft,0):0;
  if(!color||dx===undefined||dy===undefined||blur===undefined)return;
  return {...(object===undefined?{}:{blur:object}),shadow:{dx,dy,blur,color}};
}
/** 📐️ Lengths of one element against its viewport; `undefined` marks a value the element cannot be drawn with. */
function extents(element:Element,style:SvgStyle,viewport:readonly[number,number]):Extent {
  return (key,axis,fallback=0)=>{
    const source=element.getAttribute(key);if(source===null||source.trim()===""||source.trim()==="auto")return fallback;
    const value=svgLength(source,axis===2?Math.hypot(viewport[0],viewport[1])/Math.SQRT2:viewport[axis],Number(style["font-size"]??16));
    if(value===undefined)throw new RangeError("drawing.import.invalid-svg-dimension");return value;
  };
}
function nonnegative(value:number):number {if(!(value>=0))throw new RangeError("drawing.import.invalid-svg-dimension");return value;}
/** 🩹️ Malformed path data or points are drawn up to the first error and reported, as SVG renders them. */
function geometry(element:Element,n:Extent,truncated:()=>void):PathGeometrySegment[] {
  const tag=element.localName;
  const m=(x:number,y:number):PathGeometrySegment=>({kind:"move",to:[x,y]}),l=(x:number,y:number):PathGeometrySegment=>({kind:"line",to:[x,y]}),close:PathGeometrySegment={kind:"close"};
  if(tag==="path"){const cursor=new EditableSvgPathCursor(element.getAttribute("d")??"");cursor.advance(Number.MAX_SAFE_INTEGER);const {segments,error}=cursor.finish();if(error){if(!segments.length)throw error;truncated();}return segments;}
  if(tag==="line")return [m(n("x1",0),n("y1",1)),l(n("x2",0),n("y2",1))];
  if(tag==="rect"){
    const x=n("x",0),y=n("y",1),w=nonnegative(n("width",0)),h=nonnegative(n("height",1));
    if(!w||!h)return [];
    const auto=(key:string)=>!element.hasAttribute(key)||element.getAttribute(key)!.trim()==="auto";
    const rx=Math.min(w/2,nonnegative(auto("rx")?n("ry",1):n("rx",0))),ry=Math.min(h/2,nonnegative(auto("ry")?n("rx",0):n("ry",1)));
    if(!rx||!ry)return [m(x,y),l(x+w,y),l(x+w,y+h),l(x,y+h),close];
    const a=(x:number,y:number):PathGeometrySegment=>({kind:"arc",rx,ry,rotation:0,largeArc:false,sweep:true,to:[x,y]});
    return [m(x+rx,y),l(x+w-rx,y),a(x+w,y+ry),l(x+w,y+h-ry),a(x+w-rx,y+h),l(x+rx,y+h),a(x,y+h-ry),l(x,y+ry),a(x+rx,y),close];
  }
  if(tag==="circle"||tag==="ellipse"){
    const x=n("cx",0),y=n("cy",1),rx=nonnegative(tag==="circle"?n("r",2):n("rx",0)),ry=nonnegative(tag==="circle"?n("r",2):n("ry",1));
    if(!rx||!ry)return [];
    const a=(x:number):PathGeometrySegment=>({kind:"arc",rx,ry,rotation:0,largeArc:false,sweep:true,to:[x,y]});return [m(x+rx,y),a(x-rx),a(x+rx),close];
  }
  const source=(element.getAttribute("points")??"").trim();if(!source)return [];
  const points:number[]=[];let complete=true;
  for(const token of source.split(/[\s,]+/)){const value=svgNumber(token);if(value===undefined){complete=false;break;}points.push(value);}
  if(points.length%2){complete=false;points.pop();}
  if(!complete){if(!points.length)throw new RangeError("Invalid SVG points");truncated();}
  const segments:PathGeometrySegment[]=[];for(let i=0;i<points.length;i+=2)segments.push(i?l(points[i]!,points[i+1]!):m(points[i]!,points[i+1]!));if(tag==="polygon")segments.push(close);return segments;
}
function viewBoxOf(source:string):[number,number,number,number] {
  const box=source.trim().split(/[\s,]+/).map(v=>svgNumber(v)??NaN);
  if(box.length!==4||!(box[2]!>0&&box[3]!>0)||!box.every(Number.isFinite))throw new Error("drawing.import.svg-viewbox-needs-positive-width-and-height");
  return box as [number,number,number,number];
}
function viewBox(element:Element):[number,number,number,number]|undefined {return element.hasAttribute("viewBox")?viewBoxOf(element.getAttribute("viewBox")!):undefined;}
/** ↗️ A transform list as its matrix; one `matrix()` is taken word for word, so a written pattern placement returns unchanged. */
function placement(source:string):Matrix {
  const [,inside]=/^\s*matrix\s*\(([^()]*)\)\s*$/.exec(source)??[];
  const values=inside?.trim().split(/[\s,]+/).map(value=>svgNumber(value)??NaN);
  return values?.length===6&&values.every(Number.isFinite)?values as Matrix:drawingTransformToMatrix(parseEditableSvgTransform(source));
}
function boundingBox(segments:PathGeometrySegment[]):[number,number,number,number] {
  let current:Point=[0,0],start:Point=[0,0];const min=[Infinity,Infinity],max=[-Infinity,-Infinity];
  for(const segment of segments){
    if(segment.kind==="move"){current=segment.to;start=current;continue;}
    const bounds=segmentBounds(segment,current,start,[1,0,0,1,0,0]);for(let axis=0;axis<2;axis++){min[axis]=Math.min(min[axis]!,bounds[axis]!);max[axis]=Math.max(max[axis]!,bounds[axis]!+bounds[axis+2]!);}current=segment.kind==="close"?start:segment.to;
  }
  return [min[0]!,min[1]!,max[0]!-min[0]!,max[1]!-min[1]!];
}
const CONIC_SOURCE_BYTES=8192,CONIC_STOPS=64;
/** 🥧️ The exact conic gradient the export states on its wedge pattern as `cx cy angle;offset r g b a;…`; anything outside that form is refused. */
function conicFill(source:string,alpha:number):DrawingFill|undefined {
  if(source.length>CONIC_SOURCE_BYTES)return;
  const [head,...rows]=source.split(";",CONIC_STOPS+2).map(part=>part.trim().split(/\s+/).map(value=>svgNumber(value)??NaN));
  if(head!.length!==3||!head!.every(Number.isFinite)||!rows.length||rows.length>CONIC_STOPS)return;
  if(!rows.every((row,index)=>row.length===5&&row.every(value=>value>=0&&value<=1)&&(!index||row[0]!>=rows[index-1]![0]!)))return;
  return {kind:"conicGradient",cx:binary64(head![0]!),cy:binary64(head![1]!),angle:binary64(head![2]!),stops:rows.map(row=>({offset:binary64(row[0]!),color:words([row[1]!,row[2]!,row[3]!,row[4]!*alpha])}))};
}
/** 🖼️ `preserveAspectRatio` as the matrix that places `box` into a `width` by `height` viewport. */
function fit(source:string|null,box:readonly[number,number,number,number],width:number,height:number):Matrix {
  let sx=width/box[2],sy=height/box[3],dx=0,dy=0;
  const parts=(source??"xMidYMid meet").trim().replace(/^defer\s+/,"").split(/\s+/),align=parts[0]||"xMidYMid",mode=parts[1]??"meet";
  if(parts.length>2||!["meet","slice"].includes(mode)||!(align==="none"||/^x(Min|Mid|Max)Y(Min|Mid|Max)$/.test(align)))throw new Error("drawing.import.invalid-svg-aspect-ratio");
  if(align!=="none"){sx=sy=mode==="slice"?Math.max(sx,sy):Math.min(sx,sy);const part=(value:string)=>value==="Min"?0:value==="Mid"?.5:1;dx=(width-box[2]*sx)*part(align.slice(1,4));dy=(height-box[3]*sy)*part(align.slice(5));}
  return [sx,0,0,sy,dx-box[0]*sx,dy-box[1]*sy];
}
function viewport(root:Element):{width:number;height:number;inner:[number,number];matrix:Matrix}{
  const box=viewBox(root);
  const side=(key:"width"|"height",fallback:number)=>{const source=root.getAttribute(key);return nonnegative(source===null||!source.trim()?fallback:svgLength(source,fallback)??NaN);};
  const width=side("width",box?.[2]??300),height=side("height",box?.[3]??150);
  return {width,height,inner:box?[box[2],box[3]]:[width,height],matrix:box?fit(root.getAttribute("preserveAspectRatio"),box,width,height):[1,0,0,1,0,0]};
}
type Definitions={ids:Map<string,Element>;rules:readonly SvgRule[];report:Report};
/** 🎨️ Resolves a definition ancestor color only when a stop needs currentColor. */
function inheritedStopColor(start:Node|null,rules:readonly SvgRule[]):string{
 for(let node=start;node;node=node.parentNode){if(node.nodeType!==1)continue;const value=svgDeclaredStyle(node as Element,rules).color;if(value===undefined||value==="inherit"||value==="unset"||value.toLowerCase()==="currentcolor")continue;return value==="initial"?"black":value;}
 return "black";
}
function inheritedStopPaint(start:Node|null,key:string,rules:readonly SvgRule[]):string{
 const fallback=key==="stop-color"?"black":"1";for(let node=start;node;node=node.parentNode){if(node.nodeType!==1)continue;const value=svgDeclaredStyle(node as Element,rules)[key],keyword=value?.toLowerCase();if(keyword==="inherit")continue;if(!value||keyword==="initial"||keyword==="unset")return fallback;if(key==="stop-color"&&keyword==="currentcolor")return inheritedStopColor(node,rules);return value;}return fallback;
}
function stopStyle(stop:Element,rules:readonly SvgRule[],parentColor:()=>string,parentPaint:(key:string)=>string):SvgStyle{
 const result=svgDeclaredStyle(stop,rules);for(const key of ["stop-color","stop-opacity"]){const keyword=result[key]?.toLowerCase();if(keyword==="inherit")result[key]=parentPaint(key);else if(keyword==="initial"||keyword==="unset")delete result[key];}if(result["stop-color"]?.toLowerCase()!=="currentcolor")return result;
 const own=result.color;result.color=own===undefined||own==="inherit"||own==="unset"||own.toLowerCase()==="currentcolor"?parentColor():own==="initial"?"black":own;return result;
}
/** 🌈️ A referenced paint server as a Draw fill; `null` asks for the fallback colour, `undefined` paints nothing. */
function gradientFill(id:string,definitions:Definitions,segments:PathGeometrySegment[]|undefined,viewport:readonly[number,number],alpha:number):DrawingFill|null|undefined{
  const {ids,rules,report}=definitions;
  let element=svgTarget(ids,id);if(!element){report("reference");return null;}
  if(element.localName!=="linearGradient"&&element.localName!=="radialGradient"){report("reference");return null;}
  const radial=element.localName==="radialGradient",attrs:Record<string,string>={},seen=new Set<Element>();let sourceStops:Element[]=[],interpolated=true;
  while(element){
    if(seen.has(element)){report("reference");return null;}seen.add(element);
    const interpolation=svgDeclaredStyle(element,rules)["color-interpolation"]??"sRGB";if(interpolation!=="sRGB"&&interpolation!=="auto")interpolated=false;
    for(const attr of Array.from(element.attributes))if(attrs[attr.name]===undefined)attrs[attr.name]=attr.value;
    if(!sourceStops.length)sourceStops=elements(element).filter(child=>child.localName==="stop");
    const href=reference(element);if(!href)break;
    element=href.startsWith("#")?svgTarget(ids,href.slice(1)):undefined;if(!element){report(href.startsWith("#")?"reference":"external-reference");break;}
  }
  let last=0,parentColor:string|undefined;const parentPaint=new Map<string,string>();
  const stops=sourceStops.map(stop=>{
    const style=stopStyle(stop,rules,()=>parentColor??=inheritedStopColor(stop.parentNode,rules),key=>{let value=parentPaint.get(key);if(value===undefined){value=inheritedStopPaint(stop.parentNode,key,rules);parentPaint.set(key,value);}return value;}),offset=svgFraction(stop.getAttribute("offset")||"0")??0;last=Math.max(last,offset);
    const source=style["stop-color"]??"black",opacity=alpha*(svgFraction(style["stop-opacity"]??"1")??1);
    const color=svgColor(source.toLowerCase()==="currentcolor"?style.color??"black":source,opacity);if(!color)report("style");
    return {offset:last,color:color??[0,0,0,opacity] as [number,number,number,number]};
  });
  if(!stops.length)return undefined;if(stops.length===1)return solid(stops[0]!.color);
  if(!interpolated||(attrs.spreadMethod&&attrs.spreadMethod!=="pad"))report("gradient");
  const unit=attrs.gradientUnits??"objectBoundingBox";if(!["objectBoundingBox","userSpaceOnUse"].includes(unit)){report("gradient");return solid(stops[0]!.color);}
  if(unit==="objectBoundingBox"&&!segments){report("gradient");return solid(stops[0]!.color);}
  let matrix:Matrix;
  try{matrix=drawingTransformToMatrix(parseEditableSvgTransform(attrs.gradientTransform??""));}catch{report("gradient");return solid(stops[0]!.color);}
  if(unit==="objectBoundingBox"){const [x,y,w,h]=boundingBox(segments!);if(!(w>0&&h>0))return undefined;matrix=multiply([w,0,0,h,x,y],matrix);}
  if(radial){
    const measure=(name:string,fallback:string,reference:number)=>{const source=attrs[name]??fallback;return (source.trim().endsWith("%")?svgLength(source,unit==="objectBoundingBox"?1:reference):unit==="objectBoundingBox"?svgNumber(source):svgLength(source,reference))??NaN;};
    const cx=measure("cx","50%",viewport[0]),cy=measure("cy","50%",viewport[1]),r=measure("r","50%",Math.hypot(viewport[0],viewport[1])/Math.SQRT2);
    const fx=attrs.fx===undefined?cx:measure("fx","50%",viewport[0]),fy=attrs.fy===undefined?cy:measure("fy","50%",viewport[1]),fr=measure("fr","0%",Math.hypot(viewport[0],viewport[1])/Math.SQRT2);
    if(r===0)return solid(stops.at(-1)!.color);
    const [a,b,c,d,e,f]=matrix,scale=a*a+b*b,round=Math.abs(a*c+b*d)<=1e-9*scale&&Math.abs(scale-c*c-d*d)<=1e-9*scale;
    const x=a*cx+c*cy+e,y=b*cx+d*cy+f,radius=r*Math.sqrt(scale);
    if(!round||fx!==cx||fy!==cy||!(radius>0)||!Number.isFinite(fr)||fr<0||fr>=r||![x,y,radius].every(Number.isFinite)){report("radial-gradient");return solid(stops[0]!.color);}
    const inner=fr/r;return {kind:"radialGradient",cx:binary64(x),cy:binary64(y),r:binary64(radius),stops:stops.map(stop=>({offset:binary64(inner+stop.offset*(1-inner)),color:words(stop.color)}))};
  }
  const coordinate=(name:string,fallback:string,axis:0|1)=>{const source=attrs[name]??fallback;return (source.trim().endsWith("%")?svgLength(source,unit==="objectBoundingBox"?1:viewport[axis]):unit==="objectBoundingBox"?svgNumber(source):svgLength(source,viewport[axis]))??NaN;};
  const x=coordinate("x1","0%",0),y=coordinate("y1","0%",1),vx=coordinate("x2","100%",0)-x,vy=coordinate("y2","0%",1)-y;
  if(vx===0&&vy===0)return solid(stops.at(-1)!.color);
  const [a,b,c,d,e,f]=matrix,det=a*d-b*c,len=vx*vx+vy*vy;
  const nx=(d*vx-b*vy)/det/len,ny=(-c*vx+a*vy)/det/len,norm=nx*nx+ny*ny,x1=a*x+c*y+e,y1=b*x+d*y+f,x2=x1+nx/norm,y2=y1+ny/norm;
  if(det===0||![x1,y1,x2,y2].every(Number.isFinite)){report("gradient");return solid(stops[0]!.color);}
  return {kind:"linearGradient",x1:binary64(x1),y1:binary64(y1),x2:binary64(x2),y2:binary64(y2),stops:stops.map(stop=>({offset:binary64(stop.offset),color:words(stop.color)}))};
}
/** 🛑️ The first stop colour of a gradient chain: what stands in where a paint server cannot be kept. */
function stopColor({ids,rules}:Definitions,id:string,alpha:number):Rgba|undefined {
  const seen=new Set<Element>();
  for(let element=svgTarget(ids,id);element&&!seen.has(element);){
    seen.add(element);
    const stop=elements(element).find(child=>child.localName==="stop");
    if(stop){const style=stopStyle(stop,rules,()=>inheritedStopColor(stop.parentNode,rules),key=>inheritedStopPaint(stop.parentNode,key,rules)),source=style["stop-color"]??"black";return svgColor(source.toLowerCase()==="currentcolor"?style.color??"black":source,alpha*(svgFraction(style["stop-opacity"]??"1")??1));}
    const href=reference(element);element=href.startsWith("#")?svgTarget(ids,href.slice(1)):undefined;
  }
  return undefined;
}
/** 🖼️ The admitted file of one embedded PNG or JPEG that fits the pixels left. */
function embeddedPicture(data:string,remaining:number):DrawingImageAsset|undefined {
  const header=/^data:image\/(?:png|jpeg);base64,/.exec(data)?.[0];
  if(header===undefined)return;
  try{
    const file=base64StandardDecode(data.slice(header.length)),{width,height}=probePicture(file);
    return width*height>Math.min(remaining,16_777_216)?undefined:admitPicture(file);
  }catch{return;}
}
type Run={x:number;y:number;style:SvgStyle;content:string;preserve:boolean;chunks:[number,number,boolean][];absolute?:boolean};
/** 📝️ Text and `tspan` content as positioned runs: a run starts wherever the source states a new position. */
function preserveSpace(start:Node):boolean{for(let node:Node|null=start;node;node=node.parentNode){if(node.nodeType!==1)continue;const mode=(node as Element).getAttribute("xml:space");if(mode==="preserve"||mode==="default")return mode==="preserve";}return false;}
function textSpace(element:Element,style:SvgStyle,inherited:number,report:Report):number{let mode=inherited;const xml=element.getAttribute("xml:space");if(xml==="preserve")mode=1;else if(xml==="default")mode=0;const css=style["white-space"]?.toLowerCase();if(css===undefined)return mode;if(css==="pre")return 2;if(css==="normal"||css==="nowrap")return 0;if(css==="inherit")return inherited;report("text-formatting");return mode;}
function textStylesEqual(a:SvgStyle,b:SvgStyle):boolean{const left={...a},right={...b};delete left["white-space"];delete right["white-space"];return JSON.stringify(left)===JSON.stringify(right);}
function runs(root:Element,style:SvgStyle,definitions:Definitions,viewport:readonly[number,number]):Run[] {
  const result:Run[]=[],report=definitions.report;
  const first=(element:Element,key:string,axis:0|1,fontSize=Number(style["font-size"]??16))=>{const source=element.getAttribute(key)?.trim();if(!source)return;const parts=source.split(/[\s,]+/);if(parts.length>1)report("text-formatting");const value=svgLength(parts[0]!,viewport[axis],fontSize);if(value===undefined)throw new RangeError("drawing.import.invalid-svg-length");return value;};
  const rootMode=textSpace(root,style,preserveSpace(root)?1:0,report);let current:Run={x:first(root,"x",0)??0,y:first(root,"y",1)??0,style,content:"",preserve:rootMode!==0,chunks:[]};
  if(root.getAttribute("dx")||root.getAttribute("dy")){current.x+=first(root,"dx",0)??0;current.y+=first(root,"dy",1)??0;}
  const stack:{node:Node;style:SvgStyle;depth:number;mode:number}[]=Array.from(root.childNodes).reverse().map(node=>({node,style,depth:1,mode:rootMode}));
  while(stack.length){
    const {node,style:inheritedStyle,depth,mode:inheritedMode}=stack.pop()!;
    if(node.nodeType===3||node.nodeType===4){
      const text=node.nodeValue??"",preserve=inheritedMode!==0;if(inheritedMode===2&&/[\t\r\n]/.test(text))report("text-formatting");if(!text.trim()&&!current.content&&!preserve)continue;
      if(!current.content)current.style=inheritedStyle;else if(text.trim()&&!textStylesEqual(current.style,inheritedStyle))report("text-formatting");
      const start=current.content.length;current.content+=text;current.chunks.push([start,current.content.length,preserve]);continue;
    }
    if(node.nodeType!==1)continue;
    const element=node as Element;if(foreign(element)||["title","desc","metadata"].includes(element.localName))continue;
    if(!["tspan","a","textPath"].includes(element.localName)){report("element");continue;}
    if(element.localName==="textPath")report("element");
    if(depth>SVG_IMPORT_LIMITS.depth)throw new Error("drawing.import.svg-nesting-exceeds-the-depth-limit");
    const own=computed(element,inheritedStyle,definitions.rules,viewport,report),mode=textSpace(element,own,inheritedMode,report);
    if(own.display==="none")continue;
    const fontSize=Number(own["font-size"]??16),x=first(element,"x",0,fontSize),y=first(element,"y",1,fontSize),dx=first(element,"dx",0,fontSize),dy=first(element,"dy",1,fontSize);
    if(x!==undefined||y!==undefined||dy){
      if(current.content.trim()||current.preserve&&current.content.length)result.push(current);
      current={x:(x??current.x)+(dx??0),y:(y??current.y)+(dy??0),style:own,content:"",preserve:mode!==0,chunks:[],absolute:x!==undefined};
    }else{if(!current.content)current.preserve=mode!==0;if(dx){if(current.content.trim())report("text-formatting");else current.x+=dx;}}
    for(const child of Array.from(element.childNodes).reverse())stack.push({node:child,style:own,depth:depth+1,mode});
  }
  result.push(current);
  for(const [index,run] of result.entries()){
    const parts:string[]=[];let firstDefault=false,lastDefault=false;
    for(const [start,end,preserve] of run.chunks){let piece=run.content.slice(start,end).replace(/[\t\r\n]/g," ");if(!preserve){piece=piece.replace(/ +/g," ");if(lastDefault&&piece.startsWith(" "))piece=piece.slice(1);}if(piece){if(!parts.length)firstDefault=!preserve&&piece.startsWith(" ");parts.push(piece);lastDefault=!preserve&&piece.endsWith(" ");}}
    run.content=parts.join("");if((!index||run.absolute)&&firstDefault)run.content=run.content.slice(1);if((index===result.length-1||result[index+1]?.absolute)&&lastDefault)run.content=run.content.slice(0,-1);
  }
  return result.length>1?result.filter(run=>run.content.length>0):result;
}
export class SvgImportJob {
  private definitions:Definitions;private rootId:string;private counts:SvgDropped={};private assets:[string,DrawingImageAsset][]=[];private images=new Map<string,string>();private pixels=0;
  private pending:Pending[];private completed=0;private cancelled=false;private failed=false;private readonly anonymous=new Set<string>();private document:DrawingSnapshot|undefined;
  constructor(source:string,id:string,rootId="svg"){
    if(!id||!rootId)throw new Error("SVG import needs a document id");
    this.rootId=rootId;
    const xml=new DOMParser().parseFromString(admitSvgSource(source),"image/svg+xml"),root=xml.documentElement;
    if(!root||root.localName!=="svg"||xml.getElementsByTagName("parsererror").length)throw new Error("drawing.import.invalid-svg-document");
    const ids=new Map<string,Element>(),report:Report=kind=>{this.counts[kind]=(this.counts[kind]??0)+1;};
    let css="",count=0;
    for(const stack:{element:Element;depth:number}[]=[{element:root,depth:1}];stack.length;){
      const {element,depth}=stack.pop()!;
      if(++count>SVG_IMPORT_LIMITS.elements)throw new Error("drawing.import.svg-has-too-many-elements");
      if(depth>SVG_IMPORT_LIMITS.depth)throw new Error("drawing.import.svg-nesting-exceeds-the-depth-limit");
      const key=element.getAttribute("id");if(key&&!ids.has(key))ids.set(key,element);
      if(element.localName==="style"&&!foreign(element))css+=element.textContent??"";
      if(!exactConic(element))for(const child of elements(element).reverse())stack.push({element:child,depth:depth+1});
    }
    this.definitions={ids,rules:svgStylesheet(css,()=>report("style")),report};
    const frame=viewport(root),title=elements(root).find(node=>node.localName==="title")?.textContent?.trim()||"SVG";
    const snapshot:DrawingSnapshot={schema:"drawing.document",id,title,layers:[],assets:DrawingAssetsOwner.fromEntriesCold([]),artboard:{width:binary64(frame.width),height:binary64(frame.height)}};this.document=snapshot;
    this.pending=[{element:root,id:rootId,style:{},parent:snapshot.layers as Layer[],depth:1,viewport:frame.inner,uses:[]}];
  }
  /** 📢️ What the source holds that the built drawing does not, counted by kind. */
  dropped():SvgDropped {return {...this.counts};}
  cancel(){this.cancelled=true;this.release();}
  private release(){this.pending=[];this.definitions.ids.clear();this.assets=[];this.images.clear();this.document=undefined;}
  step(budget=64):SvgImportProgress {
    if(this.cancelled||this.failed||!this.document)throw new Error("SVG import is not available");
    if(!Number.isSafeInteger(budget)||budget<=0)throw new Error("SVG import budget must be positive");
    try {for(let i=0;i<budget&&this.pending.length;i++){
      const work=this.pending.pop()!;
      this.visit(work);
      if(!work.resume&&++this.completed>SVG_IMPORT_LIMITS.elements)throw new Error("drawing.import.svg-references-expand-to-too-many-elements");
    }}
    catch(error){this.failed=true;this.release();throw error;}
    return {completed:this.completed,pending:this.pending.length,done:this.pending.length===0};
  }
  take():DrawingSnapshot {
    if(this.cancelled||this.failed||this.pending.length||!this.document)throw new Error("SVG import is incomplete");
    const document=this.document;unwrapLoneGroup(document.layers as Layer[],this.anonymous);document.assets=DrawingAssetsOwner.fromEntriesCold(this.assets);this.release();return document;
  }
  /** 🧱️ An element that cannot be drawn as written is left out and counted; only hostile sizes and structure fail the import. */
  private visit(work:Pending){
    try{if(work.resume)work.resume();else if(work.source)this.source(work,work.source);else this.build(work);}catch(error){
      if(work.id===this.rootId||(error instanceof Error&&/limit|too many/.test(error.message)))throw error;
      this.definitions.report("invalid-geometry");
    }
  }
  /** ✂️ The content of a referenced clip path or mask, placed in the user space of the element that names it. */
  private source(work:Pending,{mode,matrix}:NonNullable<Pending["source"]>){
    const {element,id,parent,depth}=work,{report,rules}=this.definitions;
    if(depth>SVG_IMPORT_LIMITS.depth)throw new Error("drawing.import.svg-nesting-exceeds-the-depth-limit");
    const style=computed(element,{},rules,work.viewport,report),placed=multiply(matrix,drawingTransformToMatrix(parseEditableSvgTransform(element.getAttribute("transform")??"")));
    const layer:Layer={kind:"group",id,name:element.getAttribute("id")||element.localName,visible:true,locked:false,opacity:binary64(1),blendMode:"normal",transform:drawingTransformToWords(drawingMatrixToTransform(placed)),attributes:this.attributesOf({}),isolation:false,children:[]};
    if(mode!=="clip"&&element.getAttribute("maskUnits")==="userSpaceOnUse"){
      const defaults=["-10%","-10%","120%","120%"],region=["x","y","width","height"].map((key,index)=>svgLength(element.getAttribute(key)??defaults[index]!,work.viewport[index%2]!));
      if(region.some(value=>value===undefined)||region[2]!<0||region[3]!<0)report("mask");else{const [x,y,w,h]=region as [number,number,number,number];layer.attributes.compositing={mask:{mode:"clip"}};const segments=[{kind:"move",to:[x,y]},{kind:"line",to:[x+w,y]},{kind:"line",to:[x+w,y+h]},{kind:"line",to:[x,y+h]},{kind:"close"}] as PathGeometrySegment[];layer.children!.push({kind:"path",id:`${id}.region`,name:"mask region",visible:true,locked:false,opacity:binary64(1),blendMode:"normal",transform:drawingTransformToWords(drawingMatrixToTransform([1,0,0,1,0,0])),attributes:{fillRule:"nonzero",fill:solid([1,1,1,1])},segments:segments.map(drawingPathFromGeometry)} as Layer);}
    }else if(mode!=="clip"&&["x","y","width","height"].some(key=>element.hasAttribute(key)))report("mask");
    const children=elements(element);
    for(let i=children.length-1;i>=0;i--)this.pending.push({element:children[i]!,id:`${id}.${i}`,style,parent:layer.children!,depth:depth+1,viewport:work.viewport,uses:work.uses,clip:mode==="clip"});
    parent.push(layer);
  }
  private build(work:Pending){
    const before={...this.counts};
    const {element,id,parent,depth}=work,tag=element.localName,{report,rules,ids}=this.definitions;
    if(foreign(element))return;
    if(animations.has(tag)){report("animation");return;}
    if(skipped.has(tag)&&!(tag==="symbol"&&work.used))return;
    const view=work.used?undefined:this.cropView(element,work.viewport,id,work.style);
    const group=tag==="g"||tag==="svg"||tag==="a"||tag==="symbol"||tag==="switch"||tag==="use";
    if(!group&&!shapes.has(tag)&&tag!=="text"&&tag!=="image"){report("element");return;}
    if(depth>SVG_IMPORT_LIMITS.depth)throw new Error("drawing.import.svg-nesting-exceeds-the-depth-limit");
    const style=computed(element,work.style,rules,work.viewport,report),top=id===this.rootId;
    if(work.clip)Object.assign(style,{fill:"#000000","fill-opacity":"1",stroke:"none",opacity:"1","fill-rule":style["clip-rule"]??"nonzero"});
    const found=masks(style,this.definitions,work.uses,top);
    if(shapes.has(tag)&&["marker","marker-start","marker-mid","marker-end"].some(key=>style[key]!==undefined&&style[key]!=="none"))report("marker");
    if(shapes.has(tag)&&((style["vector-effect"]??"none")!=="none"||!["normal",undefined].includes(style["paint-order"])))report("style");
    const name=element.getAttribute("inkscape:label")||element.getAttribute("id")||(top?this.document!.title!:tag);
    if(depth===2&&(group||tag==="text")&&!element.getAttribute("inkscape:label")&&!element.getAttribute("id"))this.anonymous.add(id);
    let matrix=drawingTransformToMatrix(parseEditableSvgTransform(element.getAttribute("transform")??""));
    const n=extents(element,style,work.viewport);
    let inner=work.viewport,viewportClip:readonly[number,number,number,number]|undefined;
    if(top){const frame=viewport(element);matrix=multiply(matrix,frame.matrix);}
    else if(tag==="svg"||tag==="symbol"){
      const width=nonnegative(svgLength(work.used?.width??element.getAttribute("width")??"100%",work.viewport[0])??NaN),height=nonnegative(svgLength(work.used?.height??element.getAttribute("height")??"100%",work.viewport[1])??NaN),box=viewBox(element);
      if(!width||!height)return;
      matrix=multiply(matrix,[1,0,0,1,n("x",0),n("y",1)]);const placement=box&&!view?fit(element.getAttribute("preserveAspectRatio"),box,width,height):[1,0,0,1,0,0] as Matrix;if(box&&!view)matrix=multiply(matrix,placement);
      if(!view&&style.overflow!=="visible"){const [sx,,,sy,dx,dy]=placement;viewportClip=[-dx/sx+0,-dy/sy+0,width/sx,height/sy];if(!viewportClip.every(Number.isFinite))throw Error("drawing.import.invalid-svg-viewport");}
      inner=box?[box[2],box[3]]:[width,height];
    }else if(tag==="use")matrix=multiply(matrix,[1,0,0,1,n("x",0),n("y",1)]);
    const blend=blends[style["mix-blend-mode"]??"normal"],isolation=style.isolation??"auto";
    if(!blend)report("style");if(isolation!=="auto"&&isolation!=="isolate")report("style");
    const opacity=binary64(work.wrapped?1:Number(style.opacity??1)),blendMode=work.wrapped?"normal":blend??"normal";
    const mask=found[work.wrapped??0];
    if(mask){
      for(const key of Object.keys(this.counts) as (keyof typeof this.counts)[])if(before[key]===undefined)delete this.counts[key];
      Object.assign(this.counts,before);
      const group:Layer={kind:"group",id,name,visible:true,locked:false,opacity,blendMode,transform:drawingTransformToWords(drawingMatrixToTransform([1,0,0,1,0,0])),attributes:{...this.attributesOf({}),compositing:{mask:{mode:mask.mode}}},isolation:false,children:[]};
      this.pending.push({...work,id:`${id}.0`,parent:group.children!,depth:depth+1,wrapped:(work.wrapped??0)+1});
      this.pending.push({element:mask.element,id:`${id}.mask`,style:{},parent:group.children!,depth:depth+1,viewport:inner,uses:[...work.uses,mask.element],source:{mode:mask.mode,matrix}});
      parent.push(group);return;
    }
    const hidden=["hidden","collapse"].includes(style.visibility??"visible");
    const base={id,name,visible:style.display!=="none"&&(group||!hidden),locked:false,opacity,blendMode,transform:drawingTransformToWords(drawingMatrixToTransform(matrix)),attributes:this.attributesOf(unreferenced(style))};
    if(style.filter!==undefined&&style.filter!=="none"){const compositing=canonicalCompositing(effects(style.filter,this.definitions));if(compositing)base.attributes.compositing=drawingWordsOf(compositing);}
    if(view){
      const {compositing}=base.attributes as {compositing?:DrawingCompositing};
      parent.push({...base,kind:"image",attributes:{fillRule:"nonzero",...(compositing?{compositing}:{})},imageKey:view.key,width:binary64(view.width),height:binary64(view.height),...(view.crop?{crop:drawingWordsOf(view.crop)}:{})} as Layer);
      return;
    }
    if(group){
      const layer:Layer={kind:"group",...base,isolation:isolation==="isolate",children:[]};
      if(viewportClip){const [x,y,w,h]=viewportClip,attributes=layer.attributes as DrawingAttributes;attributes.compositing={...attributes.compositing,mask:{mode:"clip"}};const segments=[{kind:"move",to:[x,y]},{kind:"line",to:[x+w,y]},{kind:"line",to:[x+w,y+h]},{kind:"line",to:[x,y+h]},{kind:"close"}] as PathGeometrySegment[];layer.children!.push({kind:"path",id:`${id}.viewport`,name:"viewport",visible:true,locked:false,opacity:binary64(1),blendMode:"normal",transform:drawingTransformToWords(drawingMatrixToTransform([1,0,0,1,0,0])),attributes:{fillRule:"nonzero",fill:solid([1,1,1,1])},segments:segments.map(drawingPathFromGeometry)} as Layer);}
      const next={style,parent:layer.children!,depth:depth+1,viewport:inner,uses:work.uses,clip:work.clip};
      if(tag==="use"){
        const href=reference(element),target=href.startsWith("#")?svgTarget(ids,href.slice(1)):undefined;
        if(!href.startsWith("#"))report("external-reference");
        else if(!target||work.uses.includes(target)||target===element)report("reference");
        else this.pending.push({...next,element:target,id:`${id}.0`,uses:[...work.uses,target],used:{width:element.getAttribute("width")??undefined,height:element.getAttribute("height")??undefined}});
      }else{
        const children=elements(element);
        const chosen=tag==="switch"?children.findIndex(child=>!foreign(child)&&child.localName!=="foreignObject"&&!child.hasAttribute("requiredExtensions")):-1;
        for(let i=children.length-1;i>=0;i--)if(tag!=="switch"||i===chosen)this.pending.push({...next,element:children[i]!,id:`${id}.${i}`});
      }
      parent.push(layer);return;
    }
    if(tag==="image"){this.image(element,base,matrix,n,parent);return;}
    if(tag==="text"){this.text(element,base,matrix,style,work.viewport,parent);return;}
    const draw=(numeric:PathGeometrySegment[])=>{
      this.painted(base.attributes,style,numeric,work.viewport);
      parent.push({kind:"path",...base,segments:numeric.map(drawingPathFromGeometry)});
    };
    if(tag!=="path"){draw(geometry(element,n,()=>this.definitions.report("invalid-geometry")));return;}
    const cursor=new EditableSvgPathCursor(element.getAttribute("d")??"");
    const resume=()=>{
      if(!cursor.advance(1)){this.pending.push({...work,resume});return;}
      const {segments,error}=cursor.finish();
      if(error){if(!segments.length)throw error;this.definitions.report("invalid-geometry");}
      draw(segments);
    };
    this.pending.push({...work,resume});
  }
  /** 🎨️ Resolves the referenced paint servers of one element; without `segments` there is no bounding box to resolve against. */
  private painted(result:DrawingAttributes,style:SvgStyle,segments:PathGeometrySegment[]|undefined,viewport:readonly[number,number]){
    if(style.fill!==undefined&&/^url\(/i.test(style.fill)){
      const alpha=Number(style["fill-opacity"]??1),fill=paint(style.fill,style,alpha,this.definitions.report);
      if(fill){
        const resolved="url" in fill?this.server(fill.url,segments,viewport,alpha):solid(fill.color);
        if(resolved)result.fill=resolved;else if(resolved===null&&"url" in fill&&fill.fallback)result.fill=solid(fill.fallback);
      }
    }
    const stroke=style.stroke!==undefined&&/^url\(/i.test(style.stroke)?this.serverStroke(style,segments,viewport):undefined;
    if(stroke)result.stroke=stroke;
  }
  /** 🖍️ A stroke painted by a referenced server: a gradient or pattern stays paint, anything else becomes its stand-in colour. */
  private serverStroke(style:SvgStyle,segments:PathGeometrySegment[]|undefined,viewport:readonly[number,number]) {
    const alpha=Number(style["stroke-opacity"]??1),line=paint(style.stroke!,style,alpha,this.definitions.report);
    if(!line)return undefined;
    if(!("url" in line))return strokeOf(style,words(line.color));
    const resolved=this.server(line.url,segments,viewport,alpha);
    if(resolved===undefined)return undefined;
    if(resolved===null)return line.fallback&&strokeOf(style,words(line.fallback));
    if(resolved.kind==="solid")return strokeOf(style,resolved.color);
    const stand=resolved.kind==="conicGradient"?resolved.stops[0]!.color:words(stopColor(this.definitions,line.url,alpha)??line.fallback??[0,0,0,alpha]);
    return {...strokeOf(style,stand),paint:resolved};
  }
  /** 🌈️ A referenced paint server as a Draw paint; `null` asks for the fallback colour, `undefined` paints nothing. */
  private server(id:string,segments:PathGeometrySegment[]|undefined,viewport:readonly[number,number],alpha:number):DrawingFill|null|undefined {
    const element=svgTarget(this.definitions.ids,id),report=this.definitions.report;
    if(element?.localName!=="pattern")return gradientFill(id,this.definitions,segments,viewport,alpha);
    const conic=exactConic(element),resolved=conic?conicFill(element.getAttribute("data-semio-conic")!,alpha):this.tile(element,segments,viewport,alpha);
    if(!resolved){report("pattern");return null;}
    return resolved;
  }
  /** 🧩️ A `pattern` that covers its whole tile with exactly one embedded picture, directly or through one `use`; `undefined` for anything else. */
  private tile(pattern:Element,segments:PathGeometrySegment[]|undefined,viewport:readonly[number,number],alpha:number):DrawingFill|undefined {
    const {ids,rules}=this.definitions,attrs:Record<string,string>={},seen=new Set<Element>();let content:Element[]=[];
    for(let element:Element|undefined=pattern;element?.localName==="pattern"&&!seen.has(element);){
      seen.add(element);
      for(const attr of Array.from(element.attributes))if(attrs[attr.name]===undefined)attrs[attr.name]=attr.value;
      if(!content.length)content=drawable(element);
      const href:string=reference(element);element=href.startsWith("#")?svgTarget(ids,href.slice(1)):undefined;
    }
    const units=attrs.patternUnits??"objectBoundingBox",contentUnits=attrs.patternContentUnits??"userSpaceOnUse";
    if(content.length!==1||![units,contentUnits].every(unit=>unit==="objectBoundingBox"||unit==="userSpaceOnUse"))return;
    const relative=units==="objectBoundingBox",scaled=contentUnits==="objectBoundingBox"&&attrs.viewBox===undefined;
    const bounds=relative||scaled?segments&&boundingBox(segments):[0,0,1,1] as const;
    if(!bounds||!(bounds[2]>0&&bounds[3]>0))return;
    const side=(name:string,axis:0|1)=>{const source=(attrs[name]??"0").trim(),value=(relative?source.endsWith("%")?svgLength(source,1):svgNumber(source):svgLength(source,viewport[axis]))??NaN;return relative?value*bounds[axis+2]!:value;};
    const x=side("x",0)+(relative?bounds[0]:0),y=side("y",1)+(relative?bounds[1]:0),width=side("width",0),height=side("height",1);
    if(![x,y,width,height].every(Number.isFinite)||!(width>0&&height>0&&width<=1e9&&height<=1e9))return;
    try{
      const transform=multiply(placement(attrs.patternTransform??""),[1,0,0,1,x,y]);
      if(!transform.every(Number.isFinite)||transform[0]*transform[3]-transform[1]*transform[2]===0)return;
      let image=content[0]!,placed:Matrix=[1,0,0,1,0,0],opacity=alpha,state=tileParentState(image,rules),useDisplayed=true;
      if(image.localName==="use"){
        const useStyle=svgDeclaredStyle(image,rules);state=tileState(useStyle,state);useDisplayed=state[1];const ownOpacity=useStyle.opacity??"1";if(ownOpacity.toLowerCase()==="inherit")return;
        opacity*=svgFraction(ownOpacity)??1;
        const href=reference(image),target=href.startsWith("#")?svgTarget(ids,href.slice(1)):undefined;if(!target)return;
        const at=extents(image,{},[width,height]);
        placed=multiply(placement(image.getAttribute("transform")??""),[1,0,0,1,at("x",0),at("y",1)]);image=target;
      }
      if(image.localName!=="image"||foreign(image))return;
      const imageStyle=svgDeclaredStyle(image,rules);state=tileState(imageStyle,state);if(!state[0]||!state[1]||!useDisplayed)opacity=0;
      const imageOpacity=imageStyle.opacity??"1";if(imageOpacity.toLowerCase()==="inherit")return;
      opacity*=svgFraction(imageOpacity)??1;
      const inside:Matrix=attrs.viewBox!==undefined?fit(attrs.preserveAspectRatio??null,viewBoxOf(attrs.viewBox),width,height):scaled?[bounds[2],0,0,bounds[3],0,0]:[1,0,0,1,0,0];
      const matrix=multiply(inside,multiply(placed,placement(image.getAttribute("transform")??"")));
      if(Math.abs(matrix[1])>1e-9||Math.abs(matrix[2])>1e-9||!(matrix[0]>0&&matrix[3]>0))return;
      const data=reference(image).replace(/\s+/g,"");if(!data.startsWith("data:"))return;
      const n=extents(image,{},scaled?[1,1]:[width,height]),aspect=image.hasAttribute("preserveAspectRatio")?image.getAttribute("preserveAspectRatio"):null;
      const found=this.asset(data,asset=>{
        const wide=nonnegative(n("width",0,asset.width)),high=nonnegative(n("height",1,asset.height));
        const [sx,,,sy,dx,dy]=fit(aspect,[0,0,asset.width,asset.height],wide,high);
        if(aspect?.includes("slice")&&Math.abs(sx*asset.width-wide)+Math.abs(sy*asset.height-high)>1e-6*(wide+high))return false;
        const drawn=[matrix[0]*(n("x",0)+dx)+matrix[4],matrix[3]*(n("y",1)+dy)+matrix[5],matrix[0]*sx*asset.width,matrix[3]*sy*asset.height];
        return [0,0,width,height].every((value,index)=>Math.abs(drawn[index]!-value)<=1e-6*Math.max(width,height));
      });
      return found&&{kind:"pattern",asset:found.key,width:binary64(width),height:binary64(height),...(opacity!==1?{opacity:binary64(opacity)}:{}),transform:[binary64(transform[0]),binary64(transform[1]),binary64(transform[2]),binary64(transform[3]),binary64(transform[4]),binary64(transform[5])]};
    }catch{return;}
  }
  private attributesOf(style:SvgStyle):DrawingAttributes {return attributes(style,this.definitions.report);}
  private image(element:Element,base:Record<string,any>,matrix:Matrix,n:Extent,parent:Layer[]){
    const report=this.definitions.report,href=reference(element);
    if(!href.startsWith("data:")){report("external-reference");return;}
    const data=href.replace(/\s+/g,"");
    const found=this.asset(data);
    if(!found){report("image");return;}
    const {key,asset}=found;
    let width=nonnegative(n("width",0,asset.width)),height=nonnegative(n("height",1,asset.height)),x=n("x",0),y=n("y",1);
    if(!width||!height)return;
    const aspect=element.getAttribute("preserveAspectRatio"),[sx,,,sy,dx,dy]=fit(aspect,[0,0,asset.width,asset.height],width,height);
    const sliced=(aspect??"").split(/\s+/).includes("slice")&&!/^(?:defer\s+)?none(?:\s|$)/.test((aspect??"").trim());
    const crop=sliced?drawingWordsOf({x:Math.max(0,-dx/sx),y:Math.max(0,-dy/sy),width:Math.min(asset.width,width/sx),height:Math.min(asset.height,height/sy)}):undefined;
    if(!sliced){x+=dx;y+=dy;width=asset.width*sx;height=asset.height*sy;}
    const transform=drawingTransformToWords(drawingMatrixToTransform(multiply(matrix,[1,0,0,1,x,y])));
    const {compositing}=base.attributes as DrawingAttributes;
    parent.push({...base,kind:"image",transform,attributes:{fillRule:"nonzero",...(compositing?{compositing}:{})},imageKey:key,width:binary64(width),height:binary64(height),...(crop?{crop}:{})} as Layer);
  }
  /** 🗃️ The stored asset of one embedded picture, named by its content and kept only when `accept` takes it; every picture is charged against the pixel budget. */
  private asset(data:string,accept:(asset:DrawingImageAsset)=>boolean=()=>true):{key:string;asset:DrawingImageAsset}|undefined{
    const known=this.images.get(data),stored=this.assets.find(entry=>entry[0]===known)?.[1];
    if(known!==undefined&&stored)return accept(stored)?{key:known,asset:stored}:undefined;
    const asset=embeddedPicture(data,SVG_IMPORT_LIMITS.imagePixels-this.pixels);
    if(!asset)return;
    this.pixels+=asset.width*asset.height;
    if(!accept(asset))return;
    const key=assetName(asset);
    if(!this.assets.some(([held])=>held===key))this.assets.push([key,asset]);
    this.images.set(data,key);
    return {key,asset};
  }
  /** ✂️ A nested `svg` that only windows one stretched image is a cropped image, as the export writes it. */
  private cropView(element:Element,outer:readonly[number,number],id:string,parent:SvgStyle):{key:string;width:number;height:number;crop?:{x:number;y:number;width:number;height:number}}|undefined{
    const stretched=(node:Element)=>node.getAttribute("preserveAspectRatio")?.trim()==="none";
    if(element===element.ownerDocument.documentElement||element.localName!=="svg"||foreign(element)||!stretched(element)||["visible","initial","unset","inherit"].includes(svgDeclaredStyle(element,this.definitions.rules).overflow?.toLowerCase()??""))return;
    const own=svgDeclaredStyle(element,this.definitions.rules);if(parent["font-size"]!==undefined||own["font-size"]!==undefined||parent.visibility!==undefined&&parent.visibility!=="visible"||own.visibility!==undefined&&own.visibility!=="visible")return;
    const [image,...rest]=elements(element);
    if(!image||rest.length||foreign(image)||image.localName!=="image"||!stretched(image)||Array.from(image.attributes).some(attr=>!["x","y","width","height","preserveAspectRatio","href","xlink:href"].includes(attr.name))||Object.keys(svgDeclaredStyle(image,this.definitions.rules)).length)return;
    const box=viewBox(element);if(!box)return;
    const frame=extents(element,{},outer),width=nonnegative(frame("width",0,outer[0])),height=nonnegative(frame("height",1,outer[1]));
    const inner=extents(image,{},[box[2],box[3]]),placed=[inner("x",0),inner("y",1)],spread=[inner("width",0),inner("height",1)];
    const data=reference(image).replace(/\s+/g,"");
    if(!width||!height||!(spread[0]!>0&&spread[1]!>0)||!data.startsWith("data:"))return;
    const found=this.asset(data);if(!found)return;
    const size=[found.asset.width,found.asset.height],scale=[size[0]!/spread[0]!,size[1]!/spread[1]!];
    const raw=[(box[0]-placed[0]!)*scale[0]!,(box[1]-placed[1]!)*scale[1]!,box[2]*scale[0]!,box[3]*scale[1]!],slack=1e-6*Math.max(size[0]!,size[1]!);
    if(![0,1].every(axis=>raw[axis]!>=-slack&&raw[axis]!+raw[axis+2]!<=size[axis]!+slack))return;
    const [x,y,across,down]=[Math.max(raw[0]!,0),Math.max(raw[1]!,0),Math.min(raw[2]!,size[0]!),Math.min(raw[3]!,size[1]!)];
    return {key:found.key,width,height,...(x||y||across!==size[0]||down!==size[1]?{crop:{x:x!,y:y!,width:across!,height:down!}}:{})};
  }
  private text(element:Element,base:Record<string,any>,matrix:Matrix,style:SvgStyle,viewport:readonly[number,number],parent:Layer[]){
    const report=this.definitions.report;
    let fontMissing=false;
    const family=(value:string|undefined):ReturnType<typeof drawingFontFamilyFromCatalog>=>{
      if(value===undefined)return "anta";
      for(const name of [value,...value.split(",")])try{return drawingFontFamilyFromCatalog(name.trim().replace(/^["']|["']$/g,""));}catch{}
      fontMissing=true;return "anta";
    };
    const bold=(value:SvgStyle)=>["bold","700"].includes(value["font-weight"]??"")&&drawingFontHasFace(family(value["font-family"]),700,false);
    const span=elements(element).find(child=>child.localName==="textPath");
    const href=span?reference(span):"",target=href.startsWith("#")?svgTarget(this.definitions.ids,href.slice(1)):undefined;
    if(span&&target&&shapes.has(target.localName)){
      const own=computed(span,style,this.definitions.rules,viewport,report),shape=computed(target,{},this.definitions.rules,viewport,report);
      const segments=geometry(target,extents(target,shape,viewport),()=>report("invalid-geometry"));
      if(segments.length){
        const n=extents(element,style,viewport),size=Number(own["font-size"]??16),authored=span.getAttribute("startOffset")?.trim();
        const offset=authored===undefined||authored.endsWith("%")?undefined:svgLength(authored,viewport[0],size);
        if(authored!==undefined&&offset===undefined)report("text-formatting");
        const align=own["text-anchor"]==="end"?"end" as const:own["text-anchor"]==="middle"?"center" as const:"start" as const;
        const typography=canonicalTextTypography({align,letterSpacing:svgLength(own["letter-spacing"]??"0",viewport[0],size)??0,italic:own["font-style"]==="italic",weight:bold(own)?700:400});
        const attributes=this.attributesOf(unreferenced(own)),unpainted={...attributes};delete unpainted.fill;delete unpainted.stroke;
        this.painted(attributes,own,undefined,viewport);
        const {compositing}=base.attributes as DrawingAttributes;if(compositing)attributes.compositing=compositing;
        const id=`${base.id}.path`,placed=multiply(matrix,drawingTransformToMatrix(parseEditableSvgTransform(target.getAttribute("transform")??"")));
        parent.push({kind:"path",id,name:"path",visible:true,locked:false,opacity:binary64(1),blendMode:"normal",transform:drawingTransformToWords(drawingMatrixToTransform(placed)),attributes:unpainted,segments:segments.map(drawingPathFromGeometry)} as Layer);
        let content=Array.from(span.childNodes).filter(node=>node.nodeType===3||node.nodeType===4).map(node=>node.nodeValue??"").join("");const mode=textSpace(span,own,textSpace(element,style,preserveSpace(element)?1:0,report),report);if(mode===2&&/[\t\r\n]/.test(content))report("text-formatting");content=content.replace(/[\t\r\n]/g," ");if(mode===0)content=content.replace(/ +/g," " ).replace(/^ | $/g,"");
        const path={layerId:id,startOffset:binary64(offset??0),side:span.getAttribute("side")?.trim()==="right"?"right" as const:"left" as const};
        parent.push({...base,kind:"text",visible:style.display!=="none"&&own.display!=="none"&&!['hidden','collapse'].includes(own.visibility??"visible"),attributes,fontFamily:family(own["font-family"]),...(typography?{typography:drawingWordsOf(typography)}:{}),x:binary64(n("x",0)),y:binary64(n("y",1)-size),content,size:binary64(size),path} as unknown as Layer);
        if(fontMissing)report("font");
        return;
      }
    }else if(span)report("reference");
    const parts=runs(element,style,this.definitions,viewport);
    const formatted=(value:SvgStyle)=>!["start","middle","end",undefined].includes(value["text-anchor"])||!["normal","400",undefined].includes(value["font-weight"])&&!bold(value)||!["normal","italic",undefined].includes(value["font-style"])||!["normal","0",undefined].includes(value["word-spacing"])||!["none",undefined].includes(value["text-decoration"]);
    if([style,...parts.map(run=>run.style)].some(formatted))report("text-formatting");
    const own=element.hasAttribute("data-line-height")&&parts.every(run=>run.x===parts[0]!.x)?element:undefined,boxWidth=Number(own?.getAttribute("data-box-width")??0);
    const typographyOf=(run:Run)=>{
      const align=run.style["text-anchor"]==="end"?"end" as const:run.style["text-anchor"]==="middle"?"center" as const:"start" as const,spacing=svgLength(run.style["letter-spacing"]??"0",viewport[0],Number(run.style["font-size"]??16))??0;
      return canonicalTextTypography({align,letterSpacing:spacing,italic:run.style["font-style"]==="italic",weight:bold(run.style)?700:400,...(boxWidth>0?{boxWidth}:{}),...(own?{lineHeight:Number(own.getAttribute("data-line-height"))}:{})});
    };
    const lines=own?elements(own).filter(child=>child.localName==="tspan"):[];
    if(lines.length){
      const content=lines.map((line,index)=>(line.textContent??"")+(index===lines.length-1?"":line.getAttribute("data-join")==="space"?" ":line.getAttribute("data-join")==="none"?"":"\n")).join("");
      parts.splice(0,parts.length,{x:Number(lines[0]!.getAttribute("x")),y:Number(lines[0]!.getAttribute("y")),style:parts[0]?.style??style,content,preserve:true,chunks:[]});
    }
    const layer=(run:Run,id:string,name:string,shared:Record<string,any>):Layer=>{
      const typography=typographyOf(run),size=Number(run.style["font-size"]??16);
      const attributes=this.attributesOf(unreferenced(run.style));
      this.painted(attributes,run.style,undefined,viewport);
      if(parts.length===1&&base.attributes.compositing)attributes.compositing=base.attributes.compositing;
      return {...shared,kind:"text",id,name,attributes,fontFamily:family(run.style["font-family"]),...(typography?{typography:drawingWordsOf(typography)}:{}),x:binary64(run.x-boxWidth*(typography?.align==="end"?1:typography?.align==="center"?0.5:0)),y:binary64(run.y-size),content:run.content,size:binary64(size)} as Layer;
    };
    if(parts.length===1)parent.push(layer(parts[0]!,base.id,base.name,{...base,visible:style.display!=="none"&&!['hidden','collapse'].includes(parts[0]!.style.visibility??"visible")}));
    else{
      const identity={x:0,y:0,scaleX:1,scaleY:1,rotation:0,shear:0};
      parent.push({kind:"group",...base,visible:style.display!=="none",isolation:false,children:parts.map((run,index)=>layer(run,`${base.id}.${index}`,run.content.trim().slice(0,64)||"text",{visible:!["hidden","collapse"].includes(run.style.visibility??"visible"),locked:false,opacity:binary64(1),blendMode:"normal",transform:drawingTransformToWords(identity)}))} as unknown as Layer);
    }
    if(fontMissing)report("font");
  }
}
