import assert from "node:assert/strict";
const appEdits:Array<[string,string]>=[
  [
    "drawPreview, pickReferenceGrid, type ReferenceGridTarget,",
    "drawPreview, pickReferenceGrid, placeReferenceGridLabel, type ReferenceGridTarget,"
  ],
  [
    "        for(const line of input.axis.lines){",
    "        const labels:NonNullable<ReturnType<typeof placeReferenceGridLabel>>[]=[];\n        context.font=(12*pixelRatio)+\"px system-ui, sans-serif\";\n        context.textAlign=\"center\";\n        context.textBaseline=\"middle\";\n        for(const line of input.axis.lines){"
  ],
  [
    "          if(grid&&current.entities.has(id))gridTargets.push({id,start,end});",
    "          if(grid&&current.entities.has(id))gridTargets.push({id,start,end});\n          if(line.axisTag){\n            const placed=placeReferenceGridLabel(line.axisTag,start,end,context.measureText(line.axisTag).width,width,height,pixelRatio,labels);\n            if(placed)labels.push(placed);\n          }"
  ],
  [
    "        }\n      }finally{context.restore();}\n    }\n    if(input.directrix",
    "        }\n        context.setLineDash([]);\n        context.lineJoin=\"round\";\n        context.lineWidth=3*pixelRatio;\n        context.strokeStyle=\"#fff\";\n        context.fillStyle=\"#2b1539\";\n        for(const label of labels){context.strokeText(label.text,label.x,label.y);context.fillText(label.text,label.x,label.y);}\n      }finally{context.restore();}\n    }\n    if(input.directrix"
  ]
];
const axisEdits:Array<[string,string]>=[
  [
    "kind?:\"grid\";productId",
    "kind?:\"grid\";axisTag?:string;productId"
  ],
  [
    "const membership=new Map<bigint,boolean>();",
    "const membership=new Map<bigint,{forward:boolean;axisTag?:string}>();"
  ],
  [
    "membership.set(curve.value,sense.value===\"T\");",
    "const tag=axis.args[0];\n  const axisTag=tag?.kind===\"string\"&&tag.value.trim()&&!/\\p{Cc}/u.test(tag.value)?tag.value:undefined;\n  membership.set(curve.value,{forward:sense.value===\"T\",axisTag});"
  ],
  [
    "const forward=membership.get(curve.id);if(forward===undefined)return;membership.delete(curve.id);",
    "const member=membership.get(curve.id);if(!member)return;membership.delete(curve.id);"
  ],
  [
    "result.push({kind:\"grid\",productId:grid.id,representationId:rep.id,itemId:curve.id,points:forward?",
    "result.push({kind:\"grid\",axisTag:member.axisTag,productId:grid.id,representationId:rep.id,itemId:curve.id,points:member.forward?"
  ]
];
function replace(source:string,edits:readonly [string,string][]):string{
 for(const [old,replacement] of edits){
  assert.equal(source.split(old).length,2,old);
  source=source.replace(old,()=>replacement);
 }
 return source;
}
export const labelGridApp=(source:string)=>replace(source,appEdits);
export const labelGridAxis=(source:string)=>replace(source,axisEdits);
export const labelGridRender=(source:string)=>source+"\n"+"type ReferenceGridLabel={text:string;x:number;y:number;left:number;right:number;top:number;bottom:number};\n\n/** 🏷️ Places one authored tag outside an exposed endpoint while keeping boxes apart. */\nexport function placeReferenceGridLabel(text:string,start:Point,end:Point,textWidth:number,viewportWidth:number,viewportHeight:number,pixelRatio:number,occupied:readonly ReferenceGridLabel[]):ReferenceGridLabel|undefined{\n const dx=end[0]-start[0],dy=end[1]-start[1],length=Math.hypot(dx,dy),halfWidth=textWidth/2+3*pixelRatio,halfHeight=8*pixelRatio;\n if(!(length>=10*pixelRatio)||!Number.isFinite(length)||!(textWidth>0)||textWidth>160*pixelRatio)return;\n const ux=dx/length,uy=dy/length,distance=Math.abs(ux)*halfWidth+Math.abs(uy)*halfHeight+5*pixelRatio;\n const marginX=halfWidth+2*pixelRatio,marginY=halfHeight+2*pixelRatio;\n const position=(x:number,y:number):ReferenceGridLabel|undefined=>{\n  const left=x-halfWidth,right=x+halfWidth,top=y-halfHeight,bottom=y+halfHeight;\n  if(x<marginX||y<marginY||x>viewportWidth-marginX||y>viewportHeight-marginY)return;\n  if(occupied.some(box=>left<box.right&&right>box.left&&top<box.bottom&&bottom>box.top))return;\n  return {text,x,y,left,right,top,bottom};\n };\n const outside=position(start[0]-ux*distance,start[1]-uy*distance)??position(end[0]+ux*distance,end[1]+uy*distance);\n if(outside)return outside;\n let near=0,far=1;\n for(const [origin,delta,low,high] of [[start[0],dx,marginX,viewportWidth-marginX],[start[1],dy,marginY,viewportHeight-marginY]] as const){\n  if(high<=low)return;\n  if(!delta){if(origin<low||origin>high)return;continue;}\n  const a=(low-origin)/delta,b=(high-origin)/delta;\n  near=Math.max(near,Math.min(a,b));far=Math.min(far,Math.max(a,b));\n }\n if((far-near)*length<10*pixelRatio)return;\n const pad=Math.min((far-near)/2,4*pixelRatio/length),first=near+pad,last=far-pad;\n return position(start[0]+dx*first,start[1]+dy*first)??position(start[0]+dx*last,start[1]+dy*last);\n}\n\n";
