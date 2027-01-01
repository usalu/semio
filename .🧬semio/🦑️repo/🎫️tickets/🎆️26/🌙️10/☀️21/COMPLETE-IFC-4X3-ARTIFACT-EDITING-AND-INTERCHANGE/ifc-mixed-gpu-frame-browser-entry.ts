/** 🖥️ Exercises the actual GPU-to-Canvas publication and ordered picks in Chromium. */
import {paintMixedGpuPreview} from "./ifc-mixed-gpu-preview.ts";
import type {GpuFace} from "./ifc-mixed-gpu-face-plan.ts";

function verify(){
 const canvas=document.createElement("canvas");canvas.width=16;canvas.height=16;
 const context=canvas.getContext("2d")!,image=document.createElement("canvas");
 image.width=2;image.height=16;
 const pattern=image.getContext("2d")!;
 pattern.fillStyle="#ff0000";pattern.fillRect(0,0,image.width,image.height);
 const record=(fill:string,points:GpuFace["points"],opacity=1):GpuFace<HTMLCanvasElement>=>({points,paint:{fill,opacity},cornerOffset:0});
 const [a,b,c,d]=[[0,0,0],[16,0,0],[16,16,0],[0,16,0]] as const;
 const [left,right]=[[a,b,c],[a,c,d]] as const;
 const faces:GpuFace<HTMLCanvasElement>[]=[record("#00ff00",left),record("#00ff00",right)];
 const mixed={axis:"s" as const,offsetU:0,offsetV:0};
 faces.push({...record("#ff0000",left,.5),texture:{image,mixed,corners:[[0,0],[16,0],[16,16]]}});
 faces.push({...record("#ff0000",right,.5),texture:{image,mixed,corners:[[0,0],[16,16],[0,16]]}});
 faces.push(record("#0000ff",[[8,8,1],[16,8,1],[8,16,1]]));
 const picks:number[]=[];
 const draw=paintMixedGpuPreview(context,faces,{pixelRatio:1,selected:"",surfaceEdges:false},{add(index){picks.push(index);}});
 let result=draw.next();
 while(!result.done)result=draw.next();
 const at=(x:number,y:number)=>[...context.getImageData(x,y,1,1).data];
 return {painted:result.value,picks,diagonal:at(4,4),under:at(1,5),cover:at(9,9),far:at(14,14)};
}
Reflect.set(globalThis,"verifyMixedGpuFrame",verify);
