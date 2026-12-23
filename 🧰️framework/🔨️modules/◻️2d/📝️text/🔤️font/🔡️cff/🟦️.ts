/** 🔡️ CFF version 1 tables yield unhinted cubic glyph geometry from untrusted bytes, one Type 2 token or segment per turn.
 * @see https://adobe-type-tools.github.io/font-tech-notes/pdfs/5176.CFF.pdf
 * @see https://adobe-type-tools.github.io/font-tech-notes/pdfs/5177.Type2.pdf */
import {FontReader,type FontTable} from "../🟦️.ts";
import type {PathSegment} from "../../../📐️drawing-contract/🟦️.ts";

export const CFF_MAX_STACK=48,CFF_MAX_SUBROUTINE_DEPTH=10,CFF_MAX_OPERATIONS=131072,CFF_MAX_DICT_BYTES=4096;
const CFF_MAX_STEMS=96;
const messages={header:"Invalid CFF header",index:"Invalid CFF INDEX",dict:"Invalid CFF DICT",unsupported:"Unsupported CFF font",glyphCount:"CFF glyph count differs from font",select:"Invalid CFF FDSelect",charset:"Invalid CFF charset",truncated:"Truncated CFF CharString",stack:"CFF operand stack limit exceeded",operands:"Invalid CFF CharString operands",operator:"Unsupported CFF CharString operator",subroutine:"Invalid CFF subroutine index",depth:"CFF subroutine depth limit exceeded",operations:"CFF CharString operation limit exceeded",path:"CFF CharString path lacks moveto",end:"CFF CharString ends without endchar",hints:"CFF hint limit exceeded"} as const;
export type CffErrorCode=keyof typeof messages;
/** 🚨️ Refusal of an untrusted CFF source. */
export class CffError extends Error{readonly code:CffErrorCode;constructor(code:CffErrorCode){super(messages[code]);this.code=code;this.name="CffError";}}
export type CffIndex={count:number;width:number;offsets:number;base:number;end:number};
type Dict={charset:number;charstrings:number;privateDict:[number,number]|null;subrs:number;fdArray:number;fdSelect:number;ros:boolean;charstringType:number;matrix:number[]|null};
/** 🔡️ Located CFF authority of one admitted SFNT source. */
export type CffFont={table:FontTable;charstrings:CffIndex;globalSubrs:CffIndex;charset:number;privateDict:[number,number];cid:{array:CffIndex;select:number}|null;matrix:number[]|null;unitsPerEm:number};
const emptyIndex=(end:number):CffIndex=>({count:0,width:0,offsets:0,base:0,end});
const indexOffset=(r:FontReader,index:CffIndex,at:number):number=>{let value=0;for(let byte=0;byte<index.width;byte++)value=value*256+r.u8(index.offsets+at*index.width+byte);return value;};
function readIndex(r:FontReader,at:number):CffIndex{const count=r.u16(at);if(count===0)return emptyIndex(at+2);const width=r.u8(at+2);if(width<1||width>4)throw new CffError("index");const offsets=at+3;r.range(offsets,(count+1)*width);const index={count,width,offsets,base:offsets+(count+1)*width-1,end:0};if(indexOffset(r,index,0)!==1)throw new CffError("index");const last=indexOffset(r,index,count);if(last<1)throw new CffError("index");r.range(index.base+1,last-1);index.end=index.base+last;return index;}
function indexItem(r:FontReader,index:CffIndex,at:number):[number,number]{if(at>=index.count)throw new CffError("index");const from=indexOffset(r,index,at),to=indexOffset(r,index,at+1);if(from<1||to<from||index.base+to>index.end)throw new CffError("index");return[index.base+from,index.base+to];}
const offsetOperand=(value:number|undefined):number=>{if(value===undefined||!Number.isInteger(value)||value<0||value>67108864)throw new CffError("dict");return value;};
function real(r:FontReader,at:number,end:number):{value:number;at:number}{let text="";for(;;){if(at>=end)throw new CffError("dict");const byte=r.u8(at++);for(const nibble of [byte>>4,byte&15]){if(nibble===15){const value=text===""?Number.NaN:Number(text);if(!Number.isFinite(value))throw new CffError("dict");return{value,at};}if(nibble===13)throw new CffError("dict");text+=nibble<10?String(nibble):nibble===10?".":nibble===11?"E":nibble===12?"E-":"-";if(text.length>64)throw new CffError("dict");}}}
function readDict(r:FontReader,[from,end]:readonly[number,number]):Dict{
 const dict:Dict={charset:0,charstrings:0,privateDict:null,subrs:0,fdArray:0,fdSelect:0,ros:false,charstringType:2,matrix:null};
 if(end<from||end-from>CFF_MAX_DICT_BYTES)throw new CffError("dict");r.range(from,end-from);
 let stack:number[]=[];let at=from;
 while(at<end){const byte=r.u8(at++);
  if(byte<=21){let operator=byte;if(byte===12){if(at>=end)throw new CffError("dict");operator=256+r.u8(at++);}
   switch(operator){case 15:dict.charset=offsetOperand(stack.at(-1));break;case 17:dict.charstrings=offsetOperand(stack.at(-1));break;case 18:if(stack.length!==2)throw new CffError("dict");dict.privateDict=[offsetOperand(stack[0]),offsetOperand(stack[1])];break;case 19:dict.subrs=offsetOperand(stack.at(-1));break;case 262:dict.charstringType=offsetOperand(stack.at(-1));break;case 263:if(stack.length!==6)throw new CffError("dict");dict.matrix=stack;break;case 286:dict.ros=true;break;case 292:dict.fdArray=offsetOperand(stack.at(-1));break;case 293:dict.fdSelect=offsetOperand(stack.at(-1));break;}
   stack=[];continue;}
  let value:number;
  if(byte===28){at+=2;if(at>end)throw new CffError("dict");value=r.i16(at-2);}
  else if(byte===29){at+=4;if(at>end)throw new CffError("dict");value=r.u32(at-4)|0;}
  else if(byte===30)({value,at}=real(r,at,end));
  else if(byte>=32&&byte<=246)value=byte-139;
  else if(byte>=247&&byte<=254){if(at>=end)throw new CffError("dict");const next=r.u8(at++);value=byte<=250?(byte-247)*256+next+108:-(byte-251)*256-next-108;}
  else throw new CffError("dict");
  if(stack.length===CFF_MAX_STACK)throw new CffError("stack");stack.push(value);
 }
 return dict;
}
/** 📥️ Admits the header, the four leading INDEX structures and the Top DICT in constant work. */
export function readCffFont(bytes:Uint8Array,table:FontTable,unitsPerEm:number,glyphs:number):CffFont{
 const r=new FontReader(bytes,table.offset,table.offset+table.length),base=table.offset;
 if(table.length<4||r.u8(base)!==1||r.u8(base+2)<4||r.u8(base+3)<1||r.u8(base+3)>4)throw new CffError("header");
 const names=readIndex(r,base+r.u8(base+2)),tops=readIndex(r,names.end),strings=readIndex(r,tops.end),globalSubrs=readIndex(r,strings.end);
 if(names.count!==1||tops.count!==1)throw new CffError("unsupported");
 const top=readDict(r,indexItem(r,tops,0));
 if(top.charstringType!==2||top.charstrings===0)throw new CffError("unsupported");
 const charstrings=readIndex(r,base+top.charstrings);
 if(charstrings.count!==glyphs)throw new CffError("glyphCount");
 const font:CffFont={table,charstrings,globalSubrs,charset:top.charset,privateDict:[0,0],cid:null,matrix:top.matrix,unitsPerEm};
 if(top.ros){if(top.fdArray===0||top.fdSelect===0)throw new CffError("dict");const array=readIndex(r,base+top.fdArray);if(array.count<1||array.count>256)throw new CffError("select");r.range(base+top.fdSelect,1);font.cid={array,select:base+top.fdSelect};}
 else{if(!top.privateDict)throw new CffError("dict");font.privateDict=top.privateDict;}
 return font;
}
function fontDictIndex(r:FontReader,at:number,glyph:number):number{
 const format=r.u8(at);
 if(format===0)return r.u8(at+1+glyph);
 if(format!==3)throw new CffError("select");
 const count=r.u16(at+1);
 if(count===0||r.u16(at+3)!==0||glyph>=r.u16(at+3+count*3))throw new CffError("select");
 let low=0,high=count;while(high-low>1){const middle=(low+high)>>1;if(r.u16(at+3+middle*3)<=glyph)low=middle;else high=middle;}
 return r.u8(at+5+low*3);
}
function transform(font:CffFont,inner:number[]|null):number[]|null{
 if(!inner&&!font.matrix)return null;
 const identity=[1,0,0,1,0,0],a=inner??identity,b=font.matrix??identity;
 const matrix=[a[0]!*b[0]!+a[1]!*b[2]!,a[0]!*b[1]!+a[1]!*b[3]!,a[2]!*b[0]!+a[3]!*b[2]!,a[2]!*b[1]!+a[3]!*b[3]!,a[4]!*b[0]!+a[5]!*b[2]!+b[4]!,a[4]!*b[1]!+a[5]!*b[3]!+b[5]!].map(value=>value*font.unitsPerEm);
 if(matrix.some(value=>!Number.isFinite(value)||Math.abs(value)>1e9))throw new CffError("dict");
 return matrix.some((value,at)=>value!==identity[at])?matrix:null;
}
/** 🔤️ Adobe StandardEncoding code to string identifier, used only by accented `endchar`. */
function standardSid(code:number):number{
 if(code>=32&&code<=126)return code-31;if(code>=161&&code<=175)return code-65;if(code>=177&&code<=180)return code-66;if(code>=182&&code<=189)return code-67;if(code===191)return 123;if(code>=193&&code<=200)return code-69;if(code===202||code===203)return code-70;if(code>=205&&code<=208)return code-71;if(code===225)return 138;if(code===227)return 139;if(code>=232&&code<=235)return code-92;if(code===241)return 144;if(code===245)return 145;if(code>=248&&code<=251)return code-102;
 throw new CffError("charset");
}
type Accent={origin:[number,number];codes:[number,number];component:number;at:number;glyph:number};
type Piece=readonly number[]|null;
const slice=(a:readonly number[],at:number,size:number):Piece=>at+size<=a.length?a.slice(at,at+size):null;
function piece(operator:number,a:readonly number[],k:number):Piece{
 const n=a.length;
 switch(operator){
  case 5:return slice(a,2*k,2);
  case 6:case 7:return k<n?((operator===6)!==(k%2===1)?[a[k]!,0]:[0,a[k]!]):null;
  case 8:return slice(a,6*k,6);
  case 24:{const curves=(n-2)/6;return k<curves?slice(a,6*k,6):k===curves?slice(a,n-2,2):null;}
  case 25:{const lines=(n-6)/2;return k<lines?slice(a,2*k,2):k===lines?slice(a,n-6,6):null;}
  case 26:case 27:{const extra=n%4,v=slice(a,extra+4*k,4);if(!v)return null;const first=k===0&&extra===1?a[0]!:0;return operator===26?[first,v[0]!,v[1]!,v[2]!,0,v[3]!]:[v[0]!,first,v[1]!,v[2]!,v[3]!,0];}
  case 30:case 31:{const at=4*k,v=slice(a,at,4);if(!v)return null;const last=at+5===n?a[at+4]!:0;return(operator===31)!==(k%2===1)?[v[0]!,0,v[1]!,v[2]!,last,v[3]!]:[0,v[0]!,v[1]!,v[2]!,v[3]!,last];}
  case 290:return k===0?[a[0]!,0,a[1]!,a[2]!,a[3]!,0]:k===1?[a[4]!,0,a[5]!,-a[2]!,a[6]!,0]:null;
  case 291:return k<2?slice(a,6*k,6):null;
  case 292:return k===0?[a[0]!,a[1]!,a[2]!,a[3]!,a[4]!,0]:k===1?[a[5]!,0,a[6]!,a[7]!,a[8]!,-(a[1]!+a[3]!+a[7]!)]:null;
  case 293:{if(k===0)return slice(a,0,6);if(k!==1)return null;const dx=a[0]!+a[2]!+a[4]!+a[6]!+a[8]!,dy=a[1]!+a[3]!+a[5]!+a[7]!+a[9]!;return Math.abs(dx)>Math.abs(dy)?[a[6]!,a[7]!,a[8]!,a[9]!,a[10]!,-dy]:[a[6]!,a[7]!,a[8]!,a[9]!,-dx,a[10]!];}
  default:return null;
 }
}
function arity(operator:number,n:number):boolean{
 switch(operator){case 5:return n>=2&&n%2===0;case 6:case 7:return n>=1;case 8:return n>=6&&n%6===0;case 24:return n>=8&&(n-2)%6===0;case 25:return n>=8&&(n-6)%2===0;case 26:case 27:case 30:case 31:return n>=4&&n%4<=1;case 290:return n===7;case 291:return n===13;case 292:return n===9;case 293:return n===11;default:return false;}
}
/** 🎞️ Result of one interpreter turn. */
export type CffTurn={kind:"working"}|{kind:"segment";segment:PathSegment}|{kind:"done"};
const working:CffTurn={kind:"working"};
/** 🧮️ Bounded resumable Type 2 machine of one glyph. */
export class CffCharstring{
 private readonly reader:FontReader;private readonly locals:CffIndex;private readonly matrix:number[]|null;private frames:[number,number][]=[];private stack:number[]=[];private x=0;private y=0;private stems=0;private width=false;private open=false;private moving=false;private drawing:{operator:number;k:number}|null=null;private ending=false;private accent:Accent|null=null;private operations=0;
 private readonly font:CffFont;
 constructor(font:CffFont,bytes:Uint8Array,glyph:number){
  this.font=font;const base=font.table.offset,r=new FontReader(bytes,base,base+font.table.length);this.reader=r;
  let privateDict=font.privateDict,inner:number[]|null=null;
  if(font.cid){const at=fontDictIndex(r,font.cid.select,glyph);if(at>=font.cid.array.count)throw new CffError("select");const dict=readDict(r,indexItem(r,font.cid.array,at));if(!dict.privateDict)throw new CffError("dict");privateDict=dict.privateDict;inner=dict.matrix;}
  const[size,offset]=privateDict;r.range(base+offset,size);const dict=readDict(r,[base+offset,base+offset+size]);
  this.locals=dict.subrs===0?emptyIndex(0):readIndex(r,base+offset+dict.subrs);this.matrix=transform(font,inner);this.frames.push(indexItem(r,font.charstrings,glyph));
 }
 private map(x:number,y:number):[number,number]{const m=this.matrix;return m?[m[0]!*x+m[2]!*y+m[4]!,m[1]!*x+m[3]!*y+m[5]!]:[x,y];}
 private dropWidth(present:boolean):void{if(!this.width&&present)this.stack.shift();this.width=true;}
 private byte():number{const frame=this.frames.at(-1)!;if(frame[0]>=frame[1])throw new CffError("truncated");return this.reader.u8(frame[0]++);}
 private push(value:number):void{if(this.stack.length===CFF_MAX_STACK)throw new CffError("stack");this.stack.push(value);}
 private emit(d:readonly number[]):PathSegment{
  if(d.length===2){this.x+=d[0]!;this.y+=d[1]!;return{kind:"line",to:this.map(this.x,this.y)};}
  const ax=this.x+d[0]!,ay=this.y+d[1]!,bx=ax+d[2]!,by=ay+d[3]!;this.x=bx+d[4]!;this.y=by+d[5]!;return{kind:"cubic",ctrl1:this.map(ax,ay),ctrl2:this.map(bx,by),to:this.map(this.x,this.y)};
 }
 private component(accent:Accent):CffTurn{
  const r=this.reader,sid=standardSid(accent.codes[accent.component]!),glyphs=this.font.charstrings.count;let found:number|null=null;
  if(this.font.charset===0)found=sid;else if(this.font.charset<3)throw new CffError("charset");else{
   const start=this.font.table.offset+this.font.charset,format=r.u8(start);if(accent.at===0){accent.at=start+1;accent.glyph=1;}
   if(accent.glyph>=glyphs||format>2)throw new CffError("charset");
   const first=r.u16(accent.at),left=format===0?0:format===1?r.u8(accent.at+2):r.u16(accent.at+2);
   if(sid>=first&&sid<=first+left)found=accent.glyph+sid-first;else{accent.at+=format===0?2:format===1?3:4;accent.glyph+=left+1;}
  }
  if(found!==null){if(found>=glyphs)throw new CffError("charset");this.frames=[indexItem(r,this.font.charstrings,found)];this.stack=[];this.stems=0;this.width=false;this.ending=false;[this.x,this.y]=accent.component===0?[0,0]:accent.origin;accent.component++;accent.at=0;}
  return working;
 }
 /** 🎬️ Executes one token or yields one segment. */
 step():CffTurn{
  if(this.moving){if(this.open){this.open=false;return{kind:"segment",segment:{kind:"close"}};}this.moving=false;this.open=true;return{kind:"segment",segment:{kind:"move",to:this.map(this.x,this.y)}};}
  if(this.drawing){const next=piece(this.drawing.operator,this.stack,this.drawing.k);if(next){this.drawing.k++;return{kind:"segment",segment:this.emit(next)};}this.drawing=null;this.stack=[];return working;}
  if(this.ending){if(this.open){this.open=false;return{kind:"segment",segment:{kind:"close"}};}return this.accent&&this.accent.component<2?this.component(this.accent):{kind:"done"};}
  if(this.operations===CFF_MAX_OPERATIONS)throw new CffError("operations");this.operations++;
  const frame=this.frames.at(-1)!;
  if(frame[0]>=frame[1]){if(this.frames.length===1)throw new CffError("end");this.frames.pop();return working;}
  const byte=this.byte();
  if(byte===28){const high=this.byte(),low=this.byte();this.push((high*256+low)<<16>>16);return working;}
  if(byte>=32){
   if(byte<=246)this.push(byte-139);else if(byte<=250)this.push((byte-247)*256+this.byte()+108);else if(byte<=254)this.push(-(byte-251)*256-this.byte()-108);
   else{const a=this.byte(),b=this.byte(),c=this.byte(),d=this.byte();this.push((a*16777216+b*65536+c*256+d|0)/65536);}
   return working;
  }
  switch(byte){
   case 1:case 3:case 18:case 19:case 20:case 23:this.dropWidth(this.stack.length%2===1);this.stems+=this.stack.length>>1;this.stack=[];if(this.stems>CFF_MAX_STEMS)throw new CffError("hints");if(byte===19||byte===20)for(let at=0;at<(this.stems+7)>>3;at++)this.byte();break;
   case 4:case 21:case 22:{const count=byte===21?2:1;this.dropWidth(this.stack.length>count);if(this.stack.length!==count)throw new CffError("operands");if(byte===4)this.y+=this.stack[0]!;else{this.x+=this.stack[0]!;if(byte===21)this.y+=this.stack[1]!;}this.stack=[];this.moving=true;break;}
   case 5:case 6:case 7:case 8:case 24:case 25:case 26:case 27:case 30:case 31:this.draw(byte);break;
   case 10:case 29:{const value=this.stack.pop();if(value===undefined)throw new CffError("operands");const index=byte===10?this.locals:this.font.globalSubrs,at=value+(index.count<1240?107:index.count<33900?1131:32768);if(!Number.isInteger(at)||at<0||at>=index.count)throw new CffError("subroutine");if(this.frames.length>CFF_MAX_SUBROUTINE_DEPTH)throw new CffError("depth");this.frames.push(indexItem(this.reader,index,at));break;}
   case 11:if(this.frames.length===1)throw new CffError("operator");this.frames.pop();break;
   case 14:{this.dropWidth(this.stack.length===1||this.stack.length===5);if(this.stack.length===4){const[x,y,base,mark]=this.stack as[number,number,number,number];if(this.accent||this.font.cid||[base,mark].some(code=>!Number.isInteger(code)||code<0||code>255))throw new CffError("operands");this.accent={origin:[x,y],codes:[base,mark],component:0,at:0,glyph:0};}else if(this.stack.length)throw new CffError("operands");this.stack=[];this.ending=true;break;}
   case 12:{const operator=this.byte();if(operator===0)this.stack=[];else if(operator>=34&&operator<=37)this.draw(256+operator);else throw new CffError("operator");break;}
   default:throw new CffError("operator");
  }
  return working;
 }
 private draw(operator:number):void{if(!this.open)throw new CffError("path");if(!arity(operator,this.stack.length))throw new CffError("operands");this.drawing={operator,k:0};}
}
