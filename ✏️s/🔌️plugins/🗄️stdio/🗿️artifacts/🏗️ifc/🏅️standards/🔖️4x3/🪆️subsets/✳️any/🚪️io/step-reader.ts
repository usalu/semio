/** 📥️ Bounded lexical scans decode one unpublished IFC STEP graph. */
import {IFC_SOLID_SOURCE_MAX_ENTITIES} from "./solid-source-limits.ts";
import type {IfcEntity,IfcValue,IfcComplexType} from "../🧬️schema/📸️snapshot/🟦️.ts";
import {ifcCheckpoint,ifcIoLimit,IfcStepError,type IfcIoControl} from "./control.ts";
import {ifcReal} from "./step-values.ts";
import type {IfcStepSource} from "./step-source.ts";
import {part21AlphabetCharacter} from "../../../../../../../📇️registry/🧬️contract/📐️part21/🔤️lexer-and-parse/alphabets/🟦️.ts";
const letter=(char:string|undefined):boolean=>char!==undefined&&/[A-Za-z_]/.test(char);
const digit=(char:string|undefined):boolean=>char!==undefined&&char>="0"&&char<="9";

const simpleCartesianPointTail=new RegExp("^ *\\( *\\( *[+-]?\\d{1,14}(?:\\.\\d{0,14}(?:[Ee][+-]?\\d{1,3})?)? *, *[+-]?\\d{1,14}(?:\\.\\d{0,14}(?:[Ee][+-]?\\d{1,3})?)? *(, *[+-]?\\d{1,14}(?:\\.\\d{0,14}(?:[Ee][+-]?\\d{1,3})?)? *)?\\) *\\) *;");

export class IfcStepReader {
 #coordinateMode:"point-list"|"solid"|undefined;#coordinateTotal=0;#coordinateValues=new Map<bigint,string[][]>();#coordinatePending:{id:bigint;tokens:string[];invalid:boolean}|undefined;
 enableOwnedCoordinateCapture(mode:"point-list"|"solid"):void{this.#coordinateMode=mode;}
 takeOwnedCoordinateCapture():Map<bigint,string[][]>{this.#coordinateMode=undefined;const result=this.#coordinateValues;this.#coordinateValues=new Map();return result;}
 #coordinateToken(token:string,depth:number):void{const pending=this.#coordinatePending;if(!pending||pending.invalid||depth!==(this.#coordinateMode==="solid"?1:2))return;if(token.length>(this.#coordinateMode==="solid"?104:64)||pending.tokens.length>=6144||this.#coordinateTotal+pending.tokens.length>=(this.#coordinateMode==="solid"?IFC_SOLID_SOURCE_MAX_ENTITIES*3:20000)){pending.invalid=true;pending.tokens.length=0;return;}pending.tokens.push(String.fromCharCode(...Array.from(token,c=>c.charCodeAt(0))));}
 #finishCoordinate(id:bigint,args:IfcValue[]):void{const pending=this.#coordinatePending;this.#coordinatePending=undefined;if(!pending||pending.invalid||pending.id!==id)return;const value=args[0];if(this.#coordinateMode==="solid"){
   if(args.length===1&&value?.kind==="aggregate"&&value.value.length===pending.tokens.length&&
      value.value.length<=3&&this.#coordinateValues.size<IFC_SOLID_SOURCE_MAX_ENTITIES){
    this.#coordinateTotal+=pending.tokens.length;
    this.#coordinateValues.set(id,[pending.tokens]);
   }
   return;
  }
  if(value?.kind!=="aggregate"||value.value.length===0||value.value.length>2048||this.#coordinateValues.size>=4096||value.value.length*3!==pending.tokens.length)return;for(const row of value.value)if(row.kind!=="aggregate"||row.value.length!==3||row.value.some(v=>v.kind!=="real"))return;const rows=Array.from({length:value.value.length},(_,i)=>pending.tokens.slice(i*3,i*3+3));this.#coordinateTotal+=pending.tokens.length;this.#coordinateValues.set(id,rows);}

 at=0;values=0;#last=0;readonly batch:number;readonly depth:number;readonly numeric:number;readonly valueLimit:number;
 readonly text:string;
 readonly source:IfcStepSource;readonly control:IfcIoControl;
 constructor(source:IfcStepSource,control:IfcIoControl){this.source=source;this.control=control;this.text=source.text;this.batch=ifcIoLimit(control.batchSize,256,"batchSize");this.depth=ifcIoLimit(control.maxDepth,256,"maxDepth");this.numeric=ifcIoLimit(control.maxNumericCodeUnits,4096,"maxNumericCodeUnits");this.valueLimit=ifcIoLimit(control.maxValues,10_000_000,"maxValues");}
 origin():number{return this.source.offset(this.at);}
 fail(code:string,message:string):never{throw new IfcStepError(code,message,this.origin());}
 async checkpoint(phase:string):Promise<void>{if(this.at-this.#last>=4096){this.#last=this.at;await ifcCheckpoint(this.control,phase,this.origin(),this.source.originalLength);}}

 /** 🧭 Advances to the end of the current STEP statement across quoted data and comments. */

 /** 📍 Consumes a bounded two- or three-coordinate point already checked by the native decoder. */
 async skipSimpleCartesianPoint():Promise<boolean>{
  if(this.depth<1||this.numeric<35)return false;
  const match=simpleCartesianPointTail.exec(this.text.slice(this.at,this.at+256));
  if(!match)return false;
  const old=this.values,count=match[1]?4:3;
  if(old+count>this.valueLimit)return false;
  this.values=old+count;
  this.at+=match[0].length;
  if(Math.floor(old/this.batch)!==Math.floor(this.values/this.batch))
   await ifcCheckpoint(this.control,"parse-values",this.origin(),this.source.originalLength);
  await this.checkpoint("parse-number");
  return true;
 }
 async skipStatementTail(phase:string):Promise<void>{
  let checkpoint=this.at;
  while(this.at<this.text.length){
   const char=this.text[this.at];
   if(char===";"){this.at++;return;}
   if(char==="'")await this.string();
   else if(char==='"')await this.value(0);
   else if(this.text.startsWith("/*",this.at))await this.skip();
   else this.at++;
   if(this.at-checkpoint>=4096){
    checkpoint=this.at;
    await this.checkpoint(phase);
   }
  }
  this.fail("step.syntax","Expected statement terminator");
 }
 async skip():Promise<void>{
  while(this.at<this.text.length){if(this.text[this.at]===" "){this.at++;if(this.at-this.#last>=4096)await this.checkpoint("parse-trivia");continue;}if(this.text.startsWith("\\N\\",this.at)||this.text.startsWith("\\F\\",this.at)){this.at+=3;if(this.at-this.#last>=4096)await this.checkpoint("parse-trivia");continue;}if(!this.text.startsWith("/*",this.at))return;this.at+=2;while(!this.text.startsWith("*/",this.at)){if(this.at>=this.text.length)this.fail("step.comment","Unterminated comment");this.at++;if(this.at-this.#last>=4096)await this.checkpoint("parse-trivia");}this.at+=2;}
 }
 async is(token:string):Promise<boolean>{await this.skip();return this.text.slice(this.at,this.at+token.length).toUpperCase()===token;}
 async take(token:string):Promise<void>{if(!await this.is(token))this.fail("step.syntax",`Expected ${token}`);this.at+=token.length;}
 async word():Promise<string>{
  await this.skip();if(!letter(this.text[this.at]))this.fail("step.identifier","Expected identifier");let start=this.at,result="";
  while(letter(this.text[this.at])||digit(this.text[this.at])){this.at++;if(this.at-start===4096){result+=this.text.slice(start,this.at).toUpperCase();start=this.at;await this.checkpoint("parse-identifier");}}
  return result+this.text.slice(start,this.at).toUpperCase();
 }
 async id():Promise<bigint>{await this.take("#");const start=this.at;while(digit(this.text[this.at])){if(this.at-start===20)this.fail("step.id","Instance id exceeds unsigned 64-bit range");this.at++;}if(this.at===start)this.fail("step.id","Expected positive instance id");const id=BigInt(this.text.slice(start,this.at));if(id===0n||id>18446744073709551615n)this.fail("step.id","Instance id is outside unsigned 64-bit range");return id;}
 async string():Promise<string>{
  await this.take("'");let result="",chunk="",page="A",pending=false;
  const append=(value:string):void=>{for(let i=0;i<value.length;i++){const code=value.charCodeAt(i);if(pending){if(code<0xdc00||code>0xdfff)this.fail("step.string","Unpaired Unicode surrogate");pending=false;}else if(code>=0xd800&&code<=0xdbff)pending=true;else if(code>=0xdc00&&code<=0xdfff)this.fail("step.string","Unpaired Unicode surrogate");chunk+=value[i]!;if(chunk.length>=4096&&!pending){result+=chunk;chunk="";}}};
  while(this.at<this.text.length){if(this.at-this.#last>=4096)await this.checkpoint("parse-string");const char=this.text[this.at++]!;
   if(char==="'"){if(this.text[this.at]==="'"){this.at++;append("'");continue;}if(pending)this.fail("step.string","Unpaired Unicode surrogate");return result+chunk;}
   if(char!=="\\"){if(char.charCodeAt(0)<32)this.fail("step.string","Control character in string");append(char);continue;}
   if(pending)this.fail("step.string","Unpaired Unicode surrogate");if(this.text[this.at]==="\\"){this.at++;append("\\");continue;}if(this.text.startsWith("N\\",this.at)||this.text.startsWith("F\\",this.at)){this.at+=2;continue;}
   const directive=/^P([A-I])\\/.exec(this.text.slice(this.at,this.at+3));if(directive){page=directive[1]!;this.at+=3;continue;}
   if(this.text.startsWith("S\\",this.at)){this.at+=2;const character=part21AlphabetCharacter(page,this.text.charCodeAt(this.at++));if(character===undefined)this.fail("step.string",`Undefined ISO 8859 page ${page} character`);append(character);continue;}
   if(this.text.startsWith("X\\",this.at)){const hex=this.text.slice(this.at+2,this.at+4);if(!/^[0-9a-f]{2}$/i.test(hex))this.fail("step.string","Invalid hexadecimal escape");append(String.fromCharCode(parseInt(hex,16)));this.at+=4;continue;}
   const width=this.text.startsWith("X2\\",this.at)?4:this.text.startsWith("X4\\",this.at)?8:0;if(!width)this.fail("step.string","Unknown string escape");this.at+=3;let count=0;
   while(true){while(this.text.startsWith("\\N\\",this.at)||this.text.startsWith("\\F\\",this.at)){this.at+=3;if(this.at-this.#last>=4096)await this.checkpoint("parse-unicode");}if(this.text.startsWith("\\X0\\",this.at))break;let hex="";while(hex.length<width){if(this.text.startsWith("\\N\\",this.at)||this.text.startsWith("\\F\\",this.at)){this.at+=3;if(this.at-this.#last>=4096)await this.checkpoint("parse-unicode");continue;}const char=this.text[this.at];if(char===undefined||!/[0-9a-f]/i.test(char))this.fail("step.string","Invalid or unterminated Unicode escape");hex+=char;this.at++;}const code=parseInt(hex,16);if(code>0x10ffff||width===8&&code>=0xd800&&code<=0xdfff)this.fail("step.string","Invalid Unicode scalar");append(width===4?String.fromCharCode(code):String.fromCodePoint(code));count++;if(this.at-this.#last>=4096)await this.checkpoint("parse-unicode");}
   if(!count||pending)this.fail("step.string","Empty Unicode escape or unpaired Unicode surrogate");this.at+=4;
  }return this.fail("step.string","Unterminated string");
 }
 async args(depth=-1):Promise<IfcValue[]>{if(depth>this.depth)this.fail("step.depth","Argument nesting limit exceeded");await this.take("(");const values:IfcValue[]=[];if(!await this.is(")")){values.push(await this.value(depth+1));while(await this.is(",")){await this.take(",");values.push(await this.value(depth+1));}}await this.take(")");return values;}
 async value(depth:number):Promise<IfcValue>{
  if(depth>this.depth)this.fail("step.depth","Argument nesting limit exceeded");
  if(++this.values>this.valueLimit)this.fail("step.valueLimit","Value limit exceeded");if(this.values%this.batch===0)await ifcCheckpoint(this.control,"parse-values",this.origin(),this.source.originalLength);await this.skip();const char=this.text[this.at];
  if(char==="$"){this.at++;return{kind:"unset"};}if(char==="*"){this.at++;return{kind:"derived"};}if(char==="#")return{kind:"reference",value:await this.id()};if(char==="'")return{kind:"string",value:await this.string()};if(char==="(")return{kind:"aggregate",value:await this.args(depth)};
  if(char==="."&&letter(this.text[this.at+1])){this.at++;const value=await this.word();if(this.text[this.at]!==".")this.fail("step.syntax","Enumeration requires a contiguous closing dot");this.at++;return{kind:"enum",value};}
  if(digit(char)||char==="+"||char==="-"){const start=this.at;if(char==="+"||char==="-")this.at++;let real=false;const digits=async()=>{while(digit(this.text[this.at])){this.at++;if(this.at-start>this.numeric)this.fail("step.numericLimit","Numeric token exceeds admitted code units");if(this.at-this.#last>=4096)await this.checkpoint("parse-number");}};const first=this.at;await digits();if(this.at===first)this.fail("step.number","Numeric token requires digits");if(this.text[this.at]==="."){real=true;this.at++;await digits();}if(/[Ee]/.test(this.text[this.at]??"")){if(!real)this.fail("step.number","STEP real mantissa requires a decimal point");real=true;this.at++;if(/[+-]/.test(this.text[this.at]??""))this.at++;const exponent=this.at;await digits();if(this.at===exponent)this.fail("step.number","Exponent requires digits");}if(this.at-start>this.numeric)this.fail("step.numericLimit","Numeric token exceeds admitted code units");const token=this.text.slice(start,this.at);if(real||this.#coordinateMode==="solid")this.#coordinateToken(token,depth);if(real)return ifcReal(Number(token));if(token.replace(/^[+-]/,"").length>19)this.fail("step.integer","Integer exceeds signed 64-bit range");const integer=BigInt(token);if(integer< -9223372036854775808n||integer>9223372036854775807n)this.fail("step.integer","Integer outside signed 64-bit range");return{kind:"integer",value:integer};}
  if(char==='"'){this.at++;let result="",chunk="";while(this.text[this.at]!=='"'){if(this.at>=this.text.length)this.fail("step.binary","Unterminated binary literal");if(this.text.startsWith("\\N\\",this.at)||this.text.startsWith("\\F\\",this.at)){this.at+=3;if(this.at-this.#last>=4096)await this.checkpoint("parse-binary");continue;}if(!/[0-9A-Fa-f]/.test(this.text[this.at]!))this.fail("step.binary","Invalid hexadecimal binary literal");chunk+=this.text[this.at++]!;if(chunk.length===4096){result+=chunk.toUpperCase();chunk="";await this.checkpoint("parse-binary");}}result+=chunk.toUpperCase();this.at++;if(!result.length||!/[0-3]/.test(result[0]!)||result.length===1&&result!=="0"||result.length>1&&parseInt(result[1]!,16)>=2**(4-Number(result[0])))this.fail("step.binary","Invalid binary literal or non-zero unused high bits");return{kind:"binary",value:result};}
  const name=await this.word();return{kind:"typedValue",value:{name,items:await this.args(depth)}};
 }
 async entity():Promise<IfcEntity>{const id=await this.id();await this.take("=");if(!await this.is("(")){const name=await this.word();if(this.#coordinateMode==="point-list"&&name==="IFCCARTESIANPOINTLIST3D"||this.#coordinateMode==="solid"&&(name==="IFCCARTESIANPOINT"||name==="IFCDIRECTION"))this.#coordinatePending={id,tokens:[],invalid:false};const args=await this.args();await this.take(";");if(this.#coordinatePending)this.#finishCoordinate(id,args);return{id,name,args,complex:[]};}await this.take("(");let first:IfcComplexType|undefined;const complex:IfcComplexType[]=[];while(!await this.is(")")){const name=await this.word(),member={name,args:await this.args()};if(first)complex.push(member);else first=member;}if(!first)this.fail("step.complex","Empty complex instance");await this.take(")");await this.take(";");return{id,name:first.name,args:first.args,complex};}
}
