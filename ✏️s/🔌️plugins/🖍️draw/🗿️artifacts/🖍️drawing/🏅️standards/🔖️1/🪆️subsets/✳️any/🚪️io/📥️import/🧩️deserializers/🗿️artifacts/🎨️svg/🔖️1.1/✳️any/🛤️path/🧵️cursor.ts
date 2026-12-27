/** 🧵️ Reads path data command by command into absolute Draw segments, so a long path advances in bounded turns; what was read up to the first error is what SVG renders. */
import {parsePathGeometrySegment,type PathGeometrySegment} from "../../../../../../../../🧬️schema/🟦️.ts";

export class EditableSvgPathCursor {
 private offset=0;private command="";private current:[number,number]=[0,0];private start:[number,number]=[0,0];private cubic:[number,number]|null=null;private quad:[number,number]|null=null;private closed=false;
 private segments:PathGeometrySegment[]=[];private status:"active"|"read"|"cancelled"|"finished"="active";private error:Error|undefined;
 private readonly source:string;
 constructor(source:string){this.source=source;}
 /** ⏭️ Reads at most `budget` commands; true once the data or its first error is reached. */
 advance(budget:number):boolean {
  if(!Number.isSafeInteger(budget)||budget<1||!(this.status==="active"||this.status==="read"))throw new Error("Active SVG path cursor and positive budget required");
  for(let n=0;n<budget&&this.status==="active";n++){
   const complete=this.segments.length;
   try{if(!this.read())this.status="read";}catch(error){this.segments.length=complete;this.error=error instanceof Error?error:new Error(String(error));this.status="read";}
  }
  return this.status==="read";
 }
 cancel():void {if(this.status!=="finished"){this.status="cancelled";this.segments=[];}}
 finish():{segments:PathGeometrySegment[];error?:Error} {
  if(this.status!=="read")throw new Error("Complete SVG path cursor required");
  this.status="finished";const segments=this.segments,error=this.error;this.segments=[];
  return error?{segments,error}:{segments};
 }
 private read():boolean {
  const source=this.source,number=/[-+]?(?:\d*\.\d+|\d+\.?\d*)(?:[eE][-+]?\d+)?/y;
  const skip=()=>{while(this.offset<source.length && /[\t\n\r ,]/.test(source[this.offset]!))this.offset++;};
  const value=()=>{skip();number.lastIndex=this.offset;const found=number.exec(source);if(!found)throw new Error(`Missing SVG coordinate at ${this.offset}`);this.offset=number.lastIndex;const result=Number(found[0]);if(!Number.isFinite(result))throw new Error("Nonfinite SVG coordinate");return result;};
  const flag=()=>{skip();const found=source[this.offset++];if(found!=="0" && found!=="1")throw new Error("Invalid SVG arc flag");return found==="1";};
  skip();if(this.offset===source.length)return false;
  if(/[a-zA-Z]/.test(source[this.offset]!))this.command=source[this.offset++]!;
  const command=this.command,current=this.current;
  if(!command)throw new Error("SVG path requires a command");
  const kind=command.toUpperCase(),relative=command!==kind;
  if(!this.segments.length && kind!=="M")throw new Error("drawing.import.svg-path-must-start-with-a-move");
  if(this.closed && kind!=="M")this.segments.push({kind:"move",to:[...current]});
  const point=():[number,number]=>{const x=value(),y=value();return relative?[current[0]+x,current[1]+y]:[x,y];};
  let segment:PathGeometrySegment,nextCubic:[number,number]|null=null,nextQuad:[number,number]|null=null;
  switch(kind) {
    case "M":segment={kind:"move",to:point()};this.command=relative?"l":"L";break;
    case "L":segment={kind:"line",to:point()};break;
    case "H":{const x=value();segment={kind:"line",to:[x+(relative?current[0]:0),current[1]]};break;}
    case "V":{const y=value();segment={kind:"line",to:[current[0],y+(relative?current[1]:0)]};break;}
    case "C":{const ctrl1=point(),ctrl2=point(),to=point();nextCubic=ctrl2;segment={kind:"cubic",ctrl1,ctrl2,to};break;}
    case "S":{const ctrl1:[number,number]=this.cubic?[2*current[0]-this.cubic[0],2*current[1]-this.cubic[1]]:[...current],ctrl2=point(),to=point();nextCubic=ctrl2;segment={kind:"cubic",ctrl1,ctrl2,to};break;}
    case "Q":{const ctrl=point(),to=point();nextQuad=ctrl;segment={kind:"quad",ctrl,to};break;}
    case "T":{const ctrl:[number,number]=this.quad?[2*current[0]-this.quad[0],2*current[1]-this.quad[1]]:[...current],to=point();nextQuad=ctrl;segment={kind:"quad",ctrl,to};break;}
    case "A":{const rx=value(),ry=value(),rotation=value(),largeArc=flag(),sweep=flag(),to=point();if(rx<0 || ry<0)throw new Error("drawing.import.negative-svg-arc-radius");segment={kind:"arc",rx,ry,rotation,largeArc,sweep,to};break;}
    case "Z":segment={kind:"close"};this.command="";break;
    default:throw new Error(`Unknown SVG path command ${command}`);
  }
  segment=parsePathGeometrySegment(segment);
  this.current=segment.kind==="close"?[...this.start]:[...segment.to];
  if(segment.kind==="move")this.start=[...this.current];
  this.cubic=nextCubic;this.quad=nextQuad;this.closed=segment.kind==="close";this.segments.push(segment);
  return true;
 }
}
