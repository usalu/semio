/** 🎨️ SVG styling: presentation attributes, simple stylesheet selectors, inline declarations, CSS colours and absolute or relative lengths.
 * @see {@link https://www.w3.org/TR/SVG11/styling.html SVG 1.1 styling} */
import {SVG_IMPORT_LIMITS} from "../🧾️source/🟦️.ts";
export type SvgStyle=Record<string,string>;
type SvgAttributeTest=readonly [name:string,operator:string,value:string];
interface SvgCompound {readonly tag:string|undefined;readonly ids:readonly string[];readonly classes:readonly string[];readonly attributes:readonly SvgAttributeTest[]}
export interface SvgRule {readonly compounds:readonly SvgCompound[];readonly combinators:readonly string[];readonly weight:number;readonly declarations:readonly (readonly [string,string,boolean])[]}
export const SVG_PRESENTATION=["fill","fill-rule","fill-opacity","stroke","stroke-width","stroke-opacity","stroke-linecap","stroke-linejoin","stroke-dasharray","stroke-dashoffset","stroke-miterlimit","visibility","overflow","font-size","font-family","font-weight","font-style","letter-spacing","word-spacing","text-decoration","text-anchor","color","opacity","display","mix-blend-mode","isolation","clip-path","mask","filter","marker","marker-start","marker-mid","marker-end","vector-effect","paint-order","stop-color","stop-opacity","color-interpolation","clip-rule","mask-type","flood-color","flood-opacity"];
export function svgDeclarations(text:string):[string,string,boolean][] {
  return (text.match(/(?:"[^"]*"|'[^']*'|\([^)]*\)|[^;"'(])+/g)??[]).flatMap((declaration):[string,string,boolean][]=>{
    const split=declaration.indexOf(":");if(split<1)return [];
    const key=declaration.slice(0,split).trim().toLowerCase(),raw=declaration.slice(split+1),stripped=raw.replace(/!\s*important\s*$/i,""),value=stripped.trim();
    return value?[[key,value,stripped!==raw]]:[];
  });
}
const SELECTOR_PARTS=16;
/** 🧬️ One complex selector: compounds of type, universal, class, id and attribute tests joined by ` `, `>`, `+` or `~`; `undefined` for anything else. */
function selector(source:string):Pick<SvgRule,"compounds"|"combinators"|"weight">|undefined {
  const token=/\s*([>+~])\s*|(\s+)|(\*|[A-Za-z_][\w\-]*)|([.#])([\w\-]+)|\[\s*([A-Za-z_][\w\-]*)\s*(?:([~|^$*]?=)\s*(?:"([^"]*)"|'([^']*)'|([\w\-]+))\s*)?\]/y;
  const compounds:SvgCompound[]=[],combinators:string[]=[],text=source.trim();
  let open:{tag:string|undefined;ids:string[];classes:string[];attributes:SvgAttributeTest[];parts:number}|undefined,weight=0;
  while(token.lastIndex<text.length){
    const match=token.exec(text);if(!match)return;
    const [,sign,space,type,mark,name,attribute,operator,double,single,bare]=match;
    if(sign!==undefined||space!==undefined){
      if(!open||compounds.length+1>=SELECTOR_PARTS)return;
      compounds.push(open);combinators.push(sign??" ");open=undefined;continue;
    }
    if(type!==undefined&&open)return;
    open??={tag:undefined,ids:[],classes:[],attributes:[],parts:0};
    if(++open.parts>SELECTOR_PARTS)return;
    if(type!==undefined){if(type!=="*"){open.tag=type;weight+=1;}}
    else if(mark==="#"){open.ids.push(name!);weight+=1_000_000;}
    else{if(mark===".")open.classes.push(name!);else open.attributes.push([attribute!,operator??"",double??single??bare??""]);weight+=1_000;}
  }
  if(!open)return;
  compounds.push(open);
  return {compounds,combinators,weight};
}
/** 📐️ Selector lists with combinators, compounds and attribute tests; at-rules, pseudo-classes and pseudo-elements are reported through `refused`. */
export function svgStylesheet(css:string,refused:()=>void):SvgRule[] {
  if(css.length>SVG_IMPORT_LIMITS.cssBytes)throw new Error("drawing.import.svg-stylesheet-exceeds-the-size-limit");
  const source=css.replace(/\/\*[\s\S]*?\*\//g,"").replace(/<!--|-->/g,""),rules:SvgRule[]=[];
  let at=0;
  while(at<source.length){
    const open=source.indexOf("{",at),semicolon=source.indexOf(";",at),head=source.slice(at,open<0?source.length:open).trim();
    if(head.startsWith("@")&&semicolon>=0&&(open<0||semicolon<open)){refused();at=semicolon+1;continue;}
    if(open<0)break;
    let depth=1,end=open+1;for(;end<source.length&&depth;end++)depth+=source[end]==="{"?1:source[end]==="}"?-1:0;
    const body=source.slice(open+1,depth?end:end-1);at=end;
    if(head.startsWith("@")){refused();continue;}
    const declarations=svgDeclarations(body);
    for(const source of head.match(/(?:"[^"]*"|'[^']*'|\[(?:"[^"]*"|'[^']*'|[^\]"'])*\]|[^,"'\[])+/g)??[""]){
      const parsed=selector(source);
      if(!parsed){refused();continue;}
      rules.push({...parsed,declarations});
      if(rules.length>SVG_IMPORT_LIMITS.cssRules)throw new Error("drawing.import.svg-stylesheet-declares-too-many-rules");
    }
  }
  return rules.sort((left,right)=>left.weight-right.weight);
}
const parentElement=(node:Node):Element|undefined=>node.parentNode?.nodeType===1?node.parentNode as Element:undefined;
function previousElement(node:Node):Element|undefined {
  let at=node.previousSibling;while(at&&at.nodeType!==1)at=at.previousSibling;
  return at?at as Element:undefined;
}
function satisfies(element:Element,{tag,ids,classes,attributes}:SvgCompound):boolean {
  if(tag!==undefined&&tag!==element.localName)return false;
  if(ids.some(id=>id!==element.getAttribute("id")))return false;
  const names=classes.length?new Set((element.getAttribute("class")??"").split(/\s+/)):undefined;
  if(classes.some(name=>!names!.has(name)))return false;
  return attributes.every(([name,operator,value])=>{
    if(!element.hasAttribute(name))return false;
    const actual=element.getAttribute(name)!;
    switch(operator){
      case "":return true;
      case "=":return actual===value;
      case "~=":return actual.split(/\s+/).includes(value);
      case "|=":return actual===value||actual.startsWith(`${value}-`);
      case "^=":return value!==""&&actual.startsWith(value);
      case "$=":return value!==""&&actual.endsWith(value);
      default:return value!==""&&actual.includes(value);
    }
  });
}
/** 🧭️ Matches right to left; remembered failures keep backtracking linear in ancestors times compounds. */
function selects(element:Element,{compounds,combinators}:SvgRule):boolean {
  const failed=compounds.map(()=>new Set<Element>());
  const at=(node:Element,index:number):boolean=>{
    if(failed[index]!.has(node))return false;
    if(satisfies(node,compounds[index]!)){
      if(index===0)return true;
      const combinator=combinators[index-1]!,step=combinator===" "||combinator===">"?parentElement:previousElement;
      for(let next=step(node);next;next=step(next)){
        if(at(next,index-1))return true;
        if(combinator===">"||combinator==="+")break;
      }
    }
    failed[index]!.add(node);return false;
  };
  return at(element,compounds.length-1);
}
/** 🪜️ The declared properties of one element: attributes, stylesheet rules by specificity and order, the inline style, then the `!important` ones in the same order. */
export function svgDeclaredStyle(element:Element,rules:readonly SvgRule[]):SvgStyle {
  const style:SvgStyle={};
  for(const key of SVG_PRESENTATION)if(element.hasAttribute(key))style[key]=element.getAttribute(key)!.trim();
  const declared=[...rules.filter(rule=>selects(element,rule)).flatMap(rule=>rule.declarations),...svgDeclarations(element.getAttribute("style")??"")];
  for(const wanted of [false,true])for(const [key,value,important] of declared)if(important===wanted)style[key]=value;
  return style;
}
const NAMED="aliceblue:f0f8ff antiquewhite:faebd7 aqua:00ffff aquamarine:7fffd4 azure:f0ffff beige:f5f5dc bisque:ffe4c4 black:000000 blanchedalmond:ffebcd blue:0000ff blueviolet:8a2be2 brown:a52a2a burlywood:deb887 cadetblue:5f9ea0 chartreuse:7fff00 chocolate:d2691e coral:ff7f50 cornflowerblue:6495ed cornsilk:fff8dc crimson:dc143c cyan:00ffff darkblue:00008b darkcyan:008b8b darkgoldenrod:b8860b darkgray:a9a9a9 darkgreen:006400 darkgrey:a9a9a9 darkkhaki:bdb76b darkmagenta:8b008b darkolivegreen:556b2f darkorange:ff8c00 darkorchid:9932cc darkred:8b0000 darksalmon:e9967a darkseagreen:8fbc8f darkslateblue:483d8b darkslategray:2f4f4f darkslategrey:2f4f4f darkturquoise:00ced1 darkviolet:9400d3 deeppink:ff1493 deepskyblue:00bfff dimgray:696969 dimgrey:696969 dodgerblue:1e90ff firebrick:b22222 floralwhite:fffaf0 forestgreen:228b22 fuchsia:ff00ff gainsboro:dcdcdc ghostwhite:f8f8ff gold:ffd700 goldenrod:daa520 gray:808080 green:008000 greenyellow:adff2f grey:808080 honeydew:f0fff0 hotpink:ff69b4 indianred:cd5c5c indigo:4b0082 ivory:fffff0 khaki:f0e68c lavender:e6e6fa lavenderblush:fff0f5 lawngreen:7cfc00 lemonchiffon:fffacd lightblue:add8e6 lightcoral:f08080 lightcyan:e0ffff lightgoldenrodyellow:fafad2 lightgray:d3d3d3 lightgreen:90ee90 lightgrey:d3d3d3 lightpink:ffb6c1 lightsalmon:ffa07a lightseagreen:20b2aa lightskyblue:87cefa lightslategray:778899 lightslategrey:778899 lightsteelblue:b0c4de lightyellow:ffffe0 lime:00ff00 limegreen:32cd32 linen:faf0e6 magenta:ff00ff maroon:800000 mediumaquamarine:66cdaa mediumblue:0000cd mediumorchid:ba55d3 mediumpurple:9370db mediumseagreen:3cb371 mediumslateblue:7b68ee mediumspringgreen:00fa9a mediumturquoise:48d1cc mediumvioletred:c71585 midnightblue:191970 mintcream:f5fffa mistyrose:ffe4e1 moccasin:ffe4b5 navajowhite:ffdead navy:000080 oldlace:fdf5e6 olive:808000 olivedrab:6b8e23 orange:ffa500 orangered:ff4500 orchid:da70d6 palegoldenrod:eee8aa palegreen:98fb98 paleturquoise:afeeee palevioletred:db7093 papayawhip:ffefd5 peachpuff:ffdab9 peru:cd853f pink:ffc0cb plum:dda0dd powderblue:b0e0e6 purple:800080 rebeccapurple:663399 red:ff0000 rosybrown:bc8f8f royalblue:4169e1 saddlebrown:8b4513 salmon:fa8072 sandybrown:f4a460 seagreen:2e8b57 seashell:fff5ee sienna:a0522d silver:c0c0c0 skyblue:87ceeb slateblue:6a5acd slategray:708090 slategrey:708090 snow:fffafa springgreen:00ff7f steelblue:4682b4 tan:d2b48c teal:008080 thistle:d8bfd8 tomato:ff6347 turquoise:40e0d0 violet:ee82ee wheat:f5deb3 white:ffffff whitesmoke:f5f5f5 yellow:ffff00 yellowgreen:9acd32";
export const SVG_NAMED_COLORS:ReadonlyMap<string,string>=new Map(NAMED.split(" ").map(entry=>entry.split(":") as [string,string]));
const NUMBER=/^[+-]?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?$/;
export function svgNumber(source:string):number|undefined {const text=source.trim();return NUMBER.test(text)&&Number.isFinite(+text)?+text:undefined;}
const unit=(value:number)=>Math.max(0,Math.min(1,value));
/** 🔢️ A number or percentage, as the fraction opacity and stop offsets take. */
export function svgFraction(source:string):number|undefined {const text=source.trim(),percent=text.endsWith("%"),value=svgNumber(percent?text.slice(0,-1):text);return value===undefined?undefined:unit(percent?value/100:value);}
/** 🌈️ Hex, named, `rgb()`/`rgba()`, `hsl()`/`hsla()` and `transparent`; `alpha` multiplies the colour's own opacity. */
export function svgColor(source:string,alpha=1):[number,number,number,number]|undefined {
  const text=source.trim().replace(/\s+icc-color\([^)]*\)$/i,"").toLowerCase();
  if(text==="transparent")return [0,0,0,0];
  let hex=text.startsWith("#")?text.slice(1):SVG_NAMED_COLORS.get(text);
  if(hex!==undefined){
    if(!/^[0-9a-f]+$/.test(hex)||![3,4,6,8].includes(hex.length))return undefined;
    if(hex.length<5)hex=[...hex].map(v=>v+v).join("");
    return [parseInt(hex.slice(0,2),16)/255,parseInt(hex.slice(2,4),16)/255,parseInt(hex.slice(4,6),16)/255,alpha*(hex.length===8?parseInt(hex.slice(6,8),16)/255:1)];
  }
  const call=/^(rgba?|hsla?)\(([^)]*)\)$/.exec(text);if(!call)return undefined;
  const values=call[2]!.trim().split(/[\s,\/]+/);if(values.length!==3&&values.length!==4)return undefined;
  const opacity=values.length===4?svgFraction(values[3]!):1;if(opacity===undefined)return undefined;
  if(call[1]!.startsWith("rgb")){
    const channels=values.slice(0,3).map(v=>{const percent=v.endsWith("%"),value=svgNumber(percent?v.slice(0,-1):v);return value===undefined?undefined:unit(value/(percent?100:255));});
    return channels.some(v=>v===undefined)?undefined:[channels[0]!,channels[1]!,channels[2]!,alpha*opacity];
  }
  const angle=/^(.+?)(grad|deg|rad|turn)?$/.exec(values[0]!)!,value=svgNumber(angle[1]!),period=angle[2]==="turn"?1:angle[2]==="grad"?400:angle[2]==="rad"?2*Math.PI:360,degrees=value===undefined?undefined:(value%period)*360/period,saturation=values[1]!.endsWith("%")?svgFraction(values[1]!):undefined,lightness=values[2]!.endsWith("%")?svgFraction(values[2]!):undefined;
  if(degrees===undefined||saturation===undefined||lightness===undefined)return undefined;
  const hue=((degrees%360)+360)%360,chroma=saturation*Math.min(lightness,1-lightness),channel=(n:number)=>{const k=(n+hue/30)%12;return unit(lightness-chroma*Math.max(-1,Math.min(k-3,9-k,1)));};
  return [channel(0),channel(8),channel(4),alpha*opacity];
}
const UNITS:Record<string,number>={"":1,px:1,pt:96/72,pc:16,mm:96/25.4,cm:96/2.54,q:96/101.6,in:96};
/** 📏️ A length in user units; percentages resolve against `reference`, `em` and `ex` against `fontSize`. */
export function svgLength(source:string,reference:number,fontSize=16):number|undefined {
  const match=/^([\s\S]*?)(%|px|pt|pc|mm|cm|in|q|em|ex)?$/i.exec(source.trim())!,value=svgNumber(match[1]!);if(value===undefined)return undefined;
  const suffix=(match[2]??"").toLowerCase(),result=value*(suffix==="%"?reference/100:suffix==="em"?fontSize:suffix==="ex"?fontSize/2:UNITS[suffix]!);
  return Number.isFinite(result)?result:undefined;
}
