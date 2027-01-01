/** 🧪 Cross-checks exact clipped preview observations against independent Three.js geometry. */
import { expect,test } from "bun:test";
import { Matrix4,Triangle,Vector3 } from "three";
import { loadTextureRasterWitness } from "./ifc-texture-raster-overlay.ts";
import fixture from "./ifc-texture-raster-case.json";

const {drawPreview,previewProjection}=await loadTextureRasterWitness();
function context():CanvasRenderingContext2D{
 const noop=()=>{};
 return new Proxy({miterLimit:10},{get:(target,key)=>Reflect.get(target,key)??noop}) as unknown as CanvasRenderingContext2D;
}
function make(){
 const mesh={positions:structuredClone(fixture.positions),indices:[0,1,2],itemId:48n};
 const texture={image:{width:2,height:2},corners:structuredClone(fixture.uv),repeatBoth:true};
 const frame={view:{meshes:[mesh],center:[0,0,0],radius:2,textures:new Map([[mesh,texture]])},camera:{yaw:0,pitch:0,zoom:1,panX:0,panY:0},
  width:400,height:400,pixelRatio:1,selected:"",identify:()=>undefined};
 const collect=(acceptMesh=mesh,acceptTexture=texture,project?:((point:number[])=>number[]),limit=16)=>{
  const rows:any[]=[];
  const job=drawPreview(context(),frame,false,project,undefined,{mesh:acceptMesh,texture:acceptTexture,limit,receive:(row:unknown)=>rows.push(row)});
  let result=job.next();while(!result.done)result=job.next();
  return {rows,faces:result.value};
 };
 return {mesh,texture,frame,collect};
}

test("actual clipped triangles retain source corners, projected fragments and repeated UVs",()=>{
 const {mesh,texture,frame,collect}=make();
 Object.assign(frame,{section:fixture.section});
 const {rows,faces}=collect();
 expect(rows).toHaveLength(2);expect(faces).toHaveLength(2);
 const source=new Triangle(...fixture.positions.map(point=>new Vector3(...point)) as [Vector3,Vector3,Vector3]);
 const projector=new Matrix4().set(70,0,0,200,0,0,-70,200,0,0.5,0,0,0,0,0,1);
 for(const row of rows){
  expect(row.mesh).toBe(mesh);expect(row.texture).toBe(texture);expect(faces).toContain(row.face);expect(row.sourceIndices).toEqual([0,1,2]);
  expect(row.side).toBe("positive");expect(row.section).toEqual(fixture.section);
  expect(Object.isFrozen(row.corners[0].world)).toBe(true);
  for(const entry of row.corners){
   const point=new Vector3(...entry.world as [number,number,number]);
   const weights=source.getBarycoord(point,new Vector3())!.toArray();
   expect(weights).toEqual(entry.weights);
   expect(point.clone().applyMatrix4(projector).toArray()).toEqual(entry.screen);
   expect(entry.uv).toEqual([0,1].map(axis=>weights.reduce((sum,w,k)=>sum+w*fixture.uv[k]![axis]!,0)));
  }
 }
 const before=[...rows[0].source[0]];
 mesh.positions[0]![0]=543;expect(rows[0].source[0]).toEqual(before);
});

test("wrong projection and owner are refused while edge-on remains indeterminate",()=>{
 const {mesh,texture,frame,collect}=make();
 const normal=collect(); expect(normal.rows).toHaveLength(1);
 expect(normal.rows[0].corners.map((row:any)=>row.weights)).toEqual([[1,0,0],[0,1,0],[0,0,1]]);
 expect(collect({...mesh}).rows).toHaveLength(0);
 expect(collect(mesh,{...texture}).rows).toHaveLength(0);
 expect(collect(mesh,texture,point=>[point[1]!,point[2]!,point[0]!]).rows).toHaveLength(0);
 expect(collect(mesh,texture,undefined,1025).rows).toHaveLength(0);
 frame.camera.yaw=Math.PI/2;
 expect(collect(mesh,texture,previewProjection(frame).project).rows[0].side).toBe("indeterminate");
 frame.camera.yaw=Math.PI;
 expect(collect().rows[0].side).toBe("negative");
 frame.camera.yaw=0;
 Object.assign(frame,{section:fixture.section});expect(collect(mesh,texture,undefined,1).rows).toHaveLength(1);
});

test("cancellation and mid-frame changes withhold a diagnostic observation",()=>{
 const {mesh,texture,frame}=make();
 mesh.indices=Array.from({length:250},()=>[0,1,2]).flat();
 texture.corners=Array.from({length:250},()=>structuredClone(fixture.uv)).flat();
 const rows:any[]=[];
 const start=()=>drawPreview(context(),frame,true,undefined,undefined,{mesh,texture,limit:10,receive:(row:unknown)=>rows.push(row)});
 const canceled=start();expect(canceled.next().done).toBe(false);canceled.return([]);expect(rows).toHaveLength(0);
 const moved=start();expect(moved.next().done).toBe(false);frame.camera.panY=0.1;
 for(const _ of moved){}expect(rows).toHaveLength(0);
 frame.camera.panY=0;
 const changed=start();expect(changed.next().done).toBe(false);texture.corners[0]![0]=5;
 for(const _ of changed){}expect(rows).toHaveLength(9);
 expect(rows.some(row=>row.face.cornerOffset===0)).toBe(false);
});

test("a raster observation cannot outlive its frame generation or an observer-induced supersession",()=>{
 const {mesh,texture,frame}=make();
 Object.assign(frame,{section:fixture.section});
 let generation=1;
 const rows:any[]=[];
 const step=drawPreview(context(),frame,false,undefined,undefined,{mesh,texture,limit:8,isCurrent:()=>generation===1,receive:(row:any)=>{
  expect(row.isCurrent()).toBe(true);
  rows.push(row);
  generation++;
 }});
 for(const _ of step){};
 expect(rows).toHaveLength(1);
 expect(rows[0].isCurrent()).toBe(false);
});
