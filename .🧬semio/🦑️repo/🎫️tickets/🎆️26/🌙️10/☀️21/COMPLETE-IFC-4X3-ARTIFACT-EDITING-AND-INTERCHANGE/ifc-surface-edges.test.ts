import {expect,test} from "bun:test";
import Ajv from "ajv/dist/2020";
import {resolve} from "node:path";
import vectors from "./ifc-surface-edges-cases.json";
import schema from "./ifc-surface-edges.schema.json";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
if(process.env.IFC_SURFACE_EDGES_OVERLAY==="1")(await import("./ifc-surface-edges-overlay.ts")).register();
const {paintPreviewFaces}=await import(resolve(root,"render.ts"));
for(const row of vectors.cases)test(row.id,()=>{
 const calls:any[]=[],stack:any[]=[],noop=()=>{},context:any={globalAlpha:1,fillStyle:"",strokeStyle:"",lineWidth:1,beginPath:noop,moveTo:noop,lineTo:noop,closePath:noop,clip:noop,setTransform:noop,save(){stack.push({globalAlpha:this.globalAlpha,fillStyle:this.fillStyle,strokeStyle:this.strokeStyle,lineWidth:this.lineWidth})},restore(){Object.assign(this,stack.pop())},fill(){calls.push({kind:"fill",color:this.fillStyle,alpha:this.globalAlpha})},stroke(){calls.push({kind:"stroke",color:this.strokeStyle,alpha:this.globalAlpha})},drawImage(){calls.push({kind:"texture",alpha:this.globalAlpha})}};
 const points=[[0,0,0],[1,0,0],[0,1,0]],paint={fill:"#123456",opacity:row.opacity},texture=row.textured?{image:{},corners:[[0,0],[1,0],[0,1]]}:undefined,faces=[{points,paint,depth:0,target:"7",texture,cornerOffset:0}],picked:number[]=[];
 const work=paintPreviewFaces(context,faces as any,{pixelRatio:1,selected:row.selected?"7":"",wireframe:row.wireframe,surfaceEdges:row.edges} as any,{add:(i:number)=>picked.push(i)} as any);let step;do{step=work.next()}while(!step.done);
 expect(calls.filter(x=>x.kind==="fill")).toHaveLength(row.fills);expect(calls.filter(x=>x.kind==="stroke")).toHaveLength(row.strokes);expect(calls.filter(x=>x.kind==="texture")).toHaveLength(row.textures);expect(picked).toEqual(row.opacity>0?[0]:[]);expect(step.value).toBe(faces);
 if(row.selected&&!row.edges&&!row.wireframe){const highlight=calls.filter(x=>x.kind==="fill").at(-1);expect(highlight.color).toBe("#ffd784");expect(highlight.alpha).toBeCloseTo(row.opacity*.3);}
});
test("schema rejects unknown fields",()=>{const v=new Ajv({strict:true}).compile(schema);expect(v(vectors)).toBe(true);expect(v({...vectors,unexpected:1})).toBe(false);});
