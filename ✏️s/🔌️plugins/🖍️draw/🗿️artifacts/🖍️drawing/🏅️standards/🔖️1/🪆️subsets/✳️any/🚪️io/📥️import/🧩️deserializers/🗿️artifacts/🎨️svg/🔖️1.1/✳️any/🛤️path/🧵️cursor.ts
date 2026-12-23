/** 🧵️ Converts decoded SVG commands in bounded turns without exposing partial geometry. */
import {parsePathGeometrySegment,type PathGeometrySegment} from "../../../../../../../../🧬️schema/🟦️.ts";
import type {PathCommand} from "../../../../../../../../../../../../../../../🗄️stdio/🗿️artifacts/🎨️svg/🏅️standards/🔖️1.1/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/🧩️document/🟦️.ts";

export class EditableSvgPathCursor {
 private index=0;private segments:PathGeometrySegment[]=[];private current:[number,number]=[0,0];private start:[number,number]=[0,0];private cubic:[number,number]|null=null;private quad:[number,number]|null=null;private closed=false;private status:"active"|"cancelled"|"failed"|"finished"="active";
 private readonly commands:readonly PathCommand[];
 constructor(commands:readonly PathCommand[]){this.commands=commands;}
 advance(budget:number):boolean{
  if(this.status!=="active"||!Number.isSafeInteger(budget)||budget<1)throw Error("Active SVG path cursor and positive budget required");
  try{for(let n=0;n<budget&&this.index<this.commands.length;n++)this.push(this.commands[this.index++]!);}catch(error){this.status="failed";throw error;}
  return this.index===this.commands.length;
 }
 private push(command:PathCommand):void{
  if(!this.segments.length&&command.cmd!=="moveTo")throw Error("drawing.import.svg-path-must-start-with-a-move");
  if(this.closed&&command.cmd!=="moveTo")this.segments.push({kind:"move",to:[...this.current]});
  const current=this.current,point=(x:number,y:number,relative:boolean):[number,number]=>relative?[current[0]+x,current[1]+y]:[x,y];let segment:PathGeometrySegment,nextCubic:[number,number]|null=null,nextQuad:[number,number]|null=null;
  switch(command.cmd){
   case "moveTo":segment={kind:"move",to:point(command.x,command.y,command.relative)};break;
   case "lineTo":segment={kind:"line",to:point(command.x,command.y,command.relative)};break;
   case "horizontalLineTo":segment={kind:"line",to:[command.x+(command.relative?current[0]:0),current[1]]};break;
   case "verticalLineTo":segment={kind:"line",to:[current[0],command.y+(command.relative?current[1]:0)]};break;
   case "curveTo":{const ctrl2=point(command.x2,command.y2,command.relative);nextCubic=ctrl2;segment={kind:"cubic",ctrl1:point(command.x1,command.y1,command.relative),ctrl2,to:point(command.x,command.y,command.relative)};break;}
   case "smoothCurveTo":{const ctrl2=point(command.x2,command.y2,command.relative);nextCubic=ctrl2;segment={kind:"cubic",ctrl1:this.cubic?[2*current[0]-this.cubic[0],2*current[1]-this.cubic[1]]:[...current],ctrl2,to:point(command.x,command.y,command.relative)};break;}
   case "quadraticCurveTo":{const ctrl=point(command.x1,command.y1,command.relative);nextQuad=ctrl;segment={kind:"quad",ctrl,to:point(command.x,command.y,command.relative)};break;}
   case "smoothQuadraticCurveTo":{const ctrl:[number,number]=this.quad?[2*current[0]-this.quad[0],2*current[1]-this.quad[1]]:[...current];nextQuad=ctrl;segment={kind:"quad",ctrl,to:point(command.x,command.y,command.relative)};break;}
   case "arc":if(command.rx<0||command.ry<0)throw Error("drawing.import.negative-svg-arc-radius");segment={kind:"arc",rx:command.rx,ry:command.ry,rotation:command.xAxisRotation,largeArc:command.largeArc,sweep:command.sweep,to:point(command.x,command.y,command.relative)};break;
   case "closePath":segment={kind:"close"};break;
  }
  segment=parsePathGeometrySegment(segment);this.current=segment.kind==="close"?[...this.start]:[...segment.to];if(segment.kind==="move")this.start=[...this.current];this.cubic=nextCubic;this.quad=nextQuad;this.closed=segment.kind==="close";this.segments.push(segment);
 }
 cancel():void{if(this.status==="active")this.status="cancelled";}
 retire(budget:number):boolean{if(!Number.isSafeInteger(budget)||budget<1||!(this.status==="cancelled"||this.status==="failed"))throw Error("Cancelled SVG path cursor and positive budget required");for(let n=0;n<budget&&this.segments.length;n++)this.segments.pop();return this.segments.length===0;}
 finish():PathGeometrySegment[]{if(this.status!=="active"||this.index!==this.commands.length)throw Error("Complete SVG path cursor required");this.status="finished";const result=this.segments;this.segments=[];return result;}
}
