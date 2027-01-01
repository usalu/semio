/** 🧪 Checks ordered face drawing and ink coverage against independent Three.js areas. */
import Ajv from "ajv";
import {expect,test} from "bun:test";
import {Triangle,Vector3} from "three";
import schema from "./ifc-mixed-gpu-face-plan-case.schema.json";
import {paintMixedGpuPreview} from "./ifc-mixed-gpu-preview.ts";
import vector from "./ifc-mixed-gpu-face-plan-case.json";
import {prepareGpuFacePass,previewStrokeTriangles,type ScreenTriangle,type GpuFace} from "./ifc-mixed-gpu-face-plan.ts";

const lift=(row:number[])=>[row[0]!,row[1]!,1] as const;
const points=[lift(vector.triangle[0]!),lift(vector.triangle[1]!),lift(vector.triangle[2]!)] as const;
const triangle=vector.triangle as unknown as ScreenTriangle;
const area=(triangles:readonly ScreenTriangle[])=>triangles.reduce((acc,row)=>{
 const [a,b,c]=row.map(([x,y])=>new Vector3(x,y,0));
 return acc+new Triangle(a,b,c).getArea();
},0);
const render={pixelRatio:1,miterLimit:10,surfaceEdges:true,selected:"first"};
const image={width:4,height:6};
const texture={image,corners:[[0,-1],[4,-1],[4,2]] as const,mixed:{axis:"s" as const,offsetU:0,offsetV:-2}};
const highlighted:GpuFace={points,texture,cornerOffset:0,target:"first",paint:{fill:"#78b3c9",opacity:1}};
const plain:GpuFace={points,cornerOffset:0,target:"second",paint:{fill:"rgb(120 179 201)",opacity:1}};

const complete=(work:ReturnType<typeof prepareGpuFacePass>)=>{
 let result=work.next();
 while(!result.done)result=work.next();
 return result.value;
};

test("native painter order, mixed atlas offsets, selections and picks survive preparation",()=>{
 expect(new Ajv({strict:true}).validate(schema,vector)).toBe(true);
 const plan=complete(prepareGpuFacePass([highlighted,plain],render))!;
 expect<string[]>(plan.commands.map(command=>command.kind)).toEqual(vector.order);
 const first=plan.commands[0];
 expect(first?.kind).toBe("texture");
 if(first?.kind!=="texture")throw Error("Expected texture");
 expect(first.image).toBe(image);
 expect(first.address).toBe("repeat-s");
 expect(first.uv).toEqual([[0,1],[4,1],[4,4]]);
 expect(plan.commands.slice(1).map(command=>command.kind==="texture"?undefined:[...command.rgba])).toEqual([
  vector.colors.selected,vector.colors.plain,vector.colors.stroke,
 ]);
 expect(plan.picks.map(pick=>pick.faceIndex)).toEqual([0,1]);
 expect(plan.picks[0]?.points).toEqual(points);
 expect(plan.picks[0]?.points).not.toBe(points);
});

test("stroke triangles preserve the independently measured miter area in either winding",()=>{
 const wide=previewStrokeTriangles(triangle,vector.strokeWidth,vector.miterLimit)!;
 expect(area(wide)).toBeCloseTo(vector.expectedRingArea,12);
 const reversed:ScreenTriangle=[triangle[0],triangle[2],triangle[1]];
 expect(area(previewStrokeTriangles(reversed,vector.strokeWidth,vector.miterLimit)!)).toBeCloseTo(vector.expectedRingArea,12);
 const beveled=area(previewStrokeTriangles(triangle,vector.strokeWidth,1)!);
 expect(beveled).toBeGreaterThan(7);
 expect(beveled).toBeLessThan(vector.expectedRingArea);
 expect(area(previewStrokeTriangles(triangle,3,vector.miterLimit)!)).toBeCloseTo(37.5,12);
});

test("degenerate texture falls back to native fill while wireframe and alpha keep their semantics",()=>{
 const uv=[[0,0],[1,1],[2,2]] as const;
 const degenerate={...highlighted,uv,paint:{fill:"#78b3c9",opacity:.5}};
 const plan=complete(prepareGpuFacePass([degenerate,plain],{...render,surfaceEdges:false}))!;
 expect(plan.commands.map(command=>command.kind)).toEqual(["fill","selection","fill"]);
 const fill=plan.commands[0],selection=plan.commands[1];
 expect(fill?.kind==="fill"&&fill.rgba).toEqual([120,179,201,127.5]);
 expect(selection?.kind==="selection"&&selection.rgba[3]).toBeCloseTo(38.25);
 const wire=complete(prepareGpuFacePass([highlighted,plain],{...render,wireframe:true}))!;
 expect(wire.commands.map(command=>command.kind)).toEqual(["stroke","stroke"]);
 const second=wire.commands[1];
 expect(second?.kind==="stroke"&&[...second.rgba]).toEqual(vector.colors.wire);
 expect(complete(prepareGpuFacePass([{...plain,paint:{fill:"red",opacity:1}}],render))).toBeUndefined();
});

test("work is cancellable before a copied face pass can be published",()=>{
 const abort=new AbortController(),work=prepareGpuFacePass(Array.from({length:300},()=>highlighted),render,abort.signal);
 expect(work.next()).toEqual({done:false,value:{completed:256,total:300}});
 abort.abort();
 expect(()=>work.next()).toThrow();
});

test("a native-valid texture beyond the GPU grant preserves the entire Canvas frame",()=>{
 const ordinary={...plain,texture:{image:{width:8192,height:1},corners:[[0,0],[8192,0],[8192,1]] as const}};
 const outside={...plain,texture:{image:{width:2,height:2},corners:[[0,0],[3,0],[3,1]] as const}};
 expect(complete(prepareGpuFacePass([highlighted,ordinary],render))).toBeUndefined();
 expect(complete(prepareGpuFacePass([highlighted,outside],render))).toBeUndefined();
});

test("WebGL allocation failure keeps painter and pick state under the native fallback",()=>{
 let create=0,draw=0,picked=0;
 const document={createElement(){create++;return {getContext(){throw Error("WebGL disabled");}};}};
 const destination={canvas:{ownerDocument:document,width:64,height:64},globalCompositeOperation:"source-over",
  getTransform:()=>({isIdentity:true}),drawImage(){draw++;},
 } as unknown as CanvasRenderingContext2D;
 const pick={add(){picked++;}};
 const face={...highlighted,texture:{...texture,image:image as HTMLCanvasElement}};
 expect(paintMixedGpuPreview(destination,[plain as GpuFace<HTMLCanvasElement>],render,pick).next()).toEqual({done:true,value:false});
 expect(create).toBe(0);
 for(let i=0;i<2;i++)expect(paintMixedGpuPreview(destination,[face],render,pick).next()).toEqual({done:true,value:false});
 expect([create,draw,picked]).toEqual([1,0,0]);
});
